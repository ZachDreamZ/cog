use std::env;
use std::fs;
use std::path::Path;
use std::io::{self, BufRead};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        print_usage();
        return;
    }

    let result = match args[1].as_str() {
        "search" => cmd_search(&args[2..]),
        "rewrite" => cmd_rewrite(&args[2..]),
        "stats" => cmd_stats(&args[2..]),
        _ => {
            eprintln!("cog: unknown command '{}'", args[1]);
            eprintln!("  try: cog search <pattern> [files...]");
            eprintln!("  try: cog rewrite <pattern> <replacement> [files...]");
            eprintln!("  try: cog stats <pattern> [files...]");
            std::process::exit(1);
        }
    };

    if let Err(e) = result {
        eprintln!("cog: error: {e}");
        std::process::exit(1);
    }
}

fn print_usage() {
    eprintln!("cog — Code Query & Transformation Toolkit");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  cog search <pattern> [files...]     Find code matching a pattern");
    eprintln!("  cog rewrite <pattern> <replacement> [files...]  Replace matched code");
    eprintln!("  cog stats <pattern> [files...]       Show match statistics");
    eprintln!();
    eprintln!("PATTERN SYNTAX:");
    eprintln!("  :[name]         Match any token (wildcard)");
    eprintln!("  :[name:ident]   Match only identifiers");
    eprintln!("  :[name:num]     Match only numbers");
    eprintln!("  :[name:str]     Match only strings");
    eprintln!("  :[name:expr]    Match any expression");
    eprintln!("  :[[name]]       Match balanced brackets {{, [, (");
    eprintln!("  ::              Literal colon (escaped)");
    eprintln!();
    eprintln!("EXAMPLES:");
    eprintln!("  cog search 'fn :[name]()' src/");
    eprintln!("  cog search 'await :[expr]' src/ --json");
    eprintln!("  cog rewrite 'old_api(:[args])' 'new_api(:[args])' src/");
    eprintln!("  cog stats 'TODO' src/ --by-file");
}

fn cmd_search(args: &[String]) -> Result<(), cog_core::CogError> {
    if args.is_empty() {
        return Err(cog_core::CogError::Parse {
            message: "missing pattern".into(),
            position: None,
        });
    }

    let pattern_str = &args[0];
    let pattern = cog_query::parse_pattern(pattern_str)?;

    let paths: Vec<String> = if args.len() > 1 {
        collect_files(&args[1..])?
    } else {
        read_stdin_lines()?
    };

    for path in &paths {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let result = cog_core::matcher::find_matches(&pattern, &content, path)?;
        for m in &result.matches {
            let line_content = content.lines().nth(m.line - 1).unwrap_or("");
            println!("{}:{}:{}: {}", result.file_path, m.line, m.column, line_content.trim());
        }
    }

    Ok(())
}

fn cmd_rewrite(args: &[String]) -> Result<(), cog_core::CogError> {
    if args.len() < 2 {
        return Err(cog_core::CogError::Parse {
            message: "missing pattern or replacement".into(),
            position: None,
        });
    }

    let pattern_str = &args[0];
    let template = &args[1];
    let rule = cog_transform::RewriteRule::new(pattern_str, template)?;

    let paths: Vec<String> = if args.len() > 2 {
        collect_files(&args[2..])?
    } else {
        read_stdin_lines()?
    };

    let mut total_files = 0;
    let mut total_rewrites = 0;

    for path in &paths {
        let source = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let result = rule.apply(&source, path)?;
        if result.matches_rewritten > 0 {
            fs::write(path, &result.rewritten)
                .map_err(|e| cog_core::CogError::Io(e, Some(Path::new(path).to_path_buf())))?;
            println!("  {}: {} replacement(s)", path, result.matches_rewritten);
            total_files += 1;
            total_rewrites += result.matches_rewritten;
        }
    }

    if total_files == 0 {
        println!("  no matches found");
    } else {
        println!("  {total_files} file(s), {total_rewrites} replacement(s)");
    }

    Ok(())
}

fn cmd_stats(args: &[String]) -> Result<(), cog_core::CogError> {
    if args.is_empty() {
        return Err(cog_core::CogError::Parse {
            message: "missing pattern".into(),
            position: None,
        });
    }

    let pattern_str = &args[0];
    let pattern = cog_query::parse_pattern(pattern_str)?;

    let paths: Vec<String> = if args.len() > 1 {
        collect_files(&args[1..])?
    } else {
        read_stdin_lines()?
    };

    let mut total_matches = 0;
    let mut files_with_matches = 0;
    let mut by_file: Vec<(String, usize)> = Vec::new();

    for path in &paths {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let result = cog_core::matcher::find_matches(&pattern, &content, path)?;
        if !result.matches.is_empty() {
            files_with_matches += 1;
            total_matches += result.matches.len();
            by_file.push((path.clone(), result.matches.len()));
        }
    }

    println!("Pattern: {pattern_str}");
    println!("  Total matches: {total_matches}");
    println!("  Files with matches: {files_with_matches}");
    println!();

    if !by_file.is_empty() {
        by_file.sort_by_key(|b| std::cmp::Reverse(b.1));
        println!("By file (top matches):");
        for (file, count) in by_file.iter().take(10) {
            println!("  {count:5}  {file}");
        }
    }

    Ok(())
}

fn collect_files(args: &[String]) -> Result<Vec<String>, cog_core::CogError> {
    let mut files = Vec::new();
    for arg in args {
        let path = Path::new(arg);
        if path.is_dir() {
            collect_dir(path, &mut files)?;
        } else if path.is_file() {
            files.push(arg.clone());
        } else {
            return Err(cog_core::CogError::Walk(format!("path not found: {arg}")));
        }
    }
    Ok(files)
}

fn collect_dir(dir: &Path, files: &mut Vec<String>) -> Result<(), cog_core::CogError> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(cog_core::CogError::from)? {
        let entry = entry.map_err(cog_core::CogError::from)?;
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            collect_dir(&path, files)?;
        } else if path.is_file() {
            if let Some(ext) = path.extension() {
                let ext = ext.to_string_lossy().to_lowercase();
                match ext.as_str() {
                    "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "go" | "rb" | "java"
                    | "c" | "cpp" | "h" | "hpp" | "toml" | "json" | "yaml" | "yml"
                    | "md" | "txt" | "sh" | "bash" | "css" | "html" | "sql" | "zig"
                    | "vue" | "svelte" | "lua" | "php" | "swift" | "kt" => {
                        files.push(path.to_string_lossy().to_string());
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn read_stdin_lines() -> Result<Vec<String>, cog_core::CogError> {
    let stdin = io::stdin();
    let lines: Vec<String> = stdin.lock().lines()
        .map_while(Result::ok)
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    Ok(lines)
}
