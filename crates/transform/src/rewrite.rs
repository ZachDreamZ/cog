use std::collections::HashMap;

use cog_core::error::CogError;
use cog_core::matcher::CapturedHole;
use cog_core::pattern::Pattern;
use cog_query::parse_pattern;

#[derive(Debug, Clone)]
pub struct RewriteRule {
    pub search: Pattern,
    pub template: String,
}

#[derive(Debug, Clone)]
pub struct RewriteResult {
    pub file_path: String,
    pub original: String,
    pub rewritten: String,
    pub matches_found: usize,
    pub matches_rewritten: usize,
}

impl RewriteRule {
    pub fn new(search_str: &str, template: &str) -> Result<Self, CogError> {
        let search = parse_pattern(search_str)?;
        Ok(RewriteRule { search, template: template.to_string() })
    }

    pub fn apply(&self, source: &str, file_path: &str) -> Result<RewriteResult, CogError> {
        let matches = cog_core::matcher::find_matches(&self.search, source, file_path)?;
        let total = matches.matches.len();
        if total == 0 {
            return Ok(RewriteResult {
                file_path: file_path.to_string(),
                original: source.to_string(),
                rewritten: source.to_string(),
                matches_found: 0,
                matches_rewritten: 0,
            });
        }

        let mut rewritten = String::new();
        let mut last_end = 0;
        let mut rewritten_count = 0;

        for m in &matches.matches {
            let replacement = apply_template(&self.template, &m.captures);
            rewritten.push_str(&source[last_end..m.start]);
            rewritten.push_str(&replacement);
            last_end = m.end;
            rewritten_count += 1;
        }
        rewritten.push_str(&source[last_end..]);

        Ok(RewriteResult {
            file_path: file_path.to_string(),
            original: source.to_string(),
            rewritten,
            matches_found: total,
            matches_rewritten: rewritten_count,
        })
    }
}

fn apply_template(template: &str, captures: &[CapturedHole]) -> String {
    let mut map = HashMap::new();
    for c in captures {
        map.insert(c.name.clone(), c.value.clone());
    }

    let mut result = String::new();
    let chars: Vec<char> = template.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        if chars[i] == ':' && i + 1 < len && chars[i + 1] == '[' {
            let mut name = String::new();
            i += 2;
            while i < len && chars[i] != ']' {
                name.push(chars[i]);
                if chars[i] == ':' && i + 1 < len {
                    break;
                }
                i += 1;
            }
            if i < len && chars[i] == ']' {
                i += 1;
            }
            if let Some(val) = map.get(name.trim()) {
                result.push_str(val);
            } else {
                result.push_str(&format!(":[{name}]"));
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }

    result
}

pub fn format_diff(result: &RewriteResult) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let _ = writeln!(out, "--- {}", result.file_path);
    let _ = writeln!(out, "+++ {}", result.file_path);

    let orig_lines: Vec<&str> = result.original.lines().collect();
    let new_lines: Vec<&str> = result.rewritten.lines().collect();

    let max = orig_lines.len().max(new_lines.len());
    for i in 0..max {
        let old = orig_lines.get(i).copied().unwrap_or("");
        let new = new_lines.get(i).copied().unwrap_or("");
        if old != new {
            let _ = writeln!(out, "-{old}");
            let _ = writeln!(out, "+{new}");
        } else {
            let _ = writeln!(out, " {old}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rewrite_simple() {
        let rule = RewriteRule::new("hello :[name]", "hi :[name]").unwrap();
        let result = rule.apply("hello world", "test.txt").unwrap();
        assert_eq!(result.matches_rewritten, 1);
        assert_eq!(result.rewritten, "hi world");
    }

    #[test]
    fn test_rewrite_no_match() {
        let rule = RewriteRule::new("foo :[x]", "bar :[x]").unwrap();
        let result = rule.apply("hello world", "test.txt").unwrap();
        assert_eq!(result.matches_found, 0);
        assert_eq!(result.rewritten, "hello world");
    }

    #[test]
    fn test_rewrite_multiple() {
        let rule = RewriteRule::new("old_api(:[args])", "new_api(:[args])").unwrap();
        let result = rule.apply("old_api(x); old_api(y)", "test.txt").unwrap();
        assert_eq!(result.matches_rewritten, 2);
        assert_eq!(result.rewritten, "new_api(x); new_api(y)");
    }

    #[test]
    fn test_rewrite_preserves_unchanged() {
        let rule = RewriteRule::new("a", "b").unwrap();
        let result = rule.apply("x a y", "test.txt").unwrap();
        assert_eq!(result.rewritten, "x b y");
    }

    #[test]
    fn test_rewrite_with_type_constraint() {
        let rule = RewriteRule::new("let :[x:ident] = :[v:num]", "const :[x]: i64 = :[v]").unwrap();
        let result = rule.apply("let count = 42", "test.txt").unwrap();
        assert_eq!(result.rewritten, "const count: i64 = 42");
    }

    #[test]
    fn test_rewrite_empty_source() {
        let rule = RewriteRule::new("foo", "bar").unwrap();
        let result = rule.apply("", "empty.txt").unwrap();
        assert_eq!(result.rewritten, "");
        assert_eq!(result.matches_found, 0);
    }

    #[test]
    fn test_rewrite_overlapping_matches() {
        let rule = RewriteRule::new("aa", "bb").unwrap();
        let result = rule.apply("aaa", "test.txt").unwrap();
        assert_eq!(result.matches_found, 1);
    }

    #[test]
    fn test_format_diff_shows_changes() {
        let result = RewriteResult {
            file_path: "test.rs".into(),
            original: "let x = 1;".into(),
            rewritten: "const x: i32 = 1;".into(),
            matches_found: 1,
            matches_rewritten: 1,
        };
        let diff = format_diff(&result);
        assert!(diff.contains("-let x = 1;"));
        assert!(diff.contains("+const x: i32 = 1;"));
    }
}
