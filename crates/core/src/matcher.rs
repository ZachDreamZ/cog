use crate::pattern::{HoleKind, Pattern, Segment};
use crate::error::CogError;

#[derive(Debug, Clone, PartialEq)]
pub struct CapturedHole {
    pub name: String,
    pub value: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub pattern: Pattern,
    pub captures: Vec<CapturedHole>,
    pub matched_text: String,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub matches: Vec<Match>,
    pub file_path: String,
    pub lines: Vec<String>,
}

pub fn find_matches(pattern: &Pattern, source: &str, file_path: &str) -> Result<MatchResult, CogError> {
    let lines: Vec<String> = source.lines().map(|l| l.to_string()).collect();
    let mut matches = Vec::new();

    if pattern.segments.is_empty() {
        return Ok(MatchResult { matches, file_path: file_path.to_string(), lines });
    }

    if pattern.is_literal() {
        let literal = pattern.literal_text();
        let mut search_start = 0;
        while let Some(pos) = source[search_start..].find(&literal) {
            let abs_pos = search_start + pos;
            let (line, col) = line_col(&lines, abs_pos);
            matches.push(Match {
                pattern: pattern.clone(),
                captures: vec![],
                matched_text: literal.clone(),
                start: abs_pos,
                end: abs_pos + literal.len(),
                line,
                column: col,
            });
            search_start = abs_pos + literal.len();
        }
    } else if pattern.segments.iter().all(|s| matches!(s, Segment::Hole(_))) {
        if let Some(mat) = try_match_at(pattern, source, 0, true)? {
            let (line, col) = line_col(&lines, mat.start);
            matches.push(Match { line, column: col, ..mat });
        }
    } else {
        let mut search_start = 0;
        while let Some(next_pos) = next_search_pos(source, search_start) {
            if let Some(mat) = try_match_at(pattern, source, next_pos, false)? {
                let (line, col) = line_col(&lines, mat.start);
                matches.push(Match { line, column: col, ..mat });
                search_start = mat.end;
            } else {
                search_start = next_pos + 1;
            }
        }
    }

    Ok(MatchResult { matches, file_path: file_path.to_string(), lines })
}

fn next_search_pos(source: &str, pos: usize) -> Option<usize> {
    if pos >= source.len() {
        return None;
    }
    Some(pos)
}

fn try_match_at(pattern: &Pattern, source: &str, start: usize, whole_text: bool) -> Result<Option<Match>, CogError> {
    let segments = &pattern.segments;

    let match_start = if whole_text {
        start
    } else {
        let first_lit = segments.iter().find_map(|s| {
            if let Segment::Literal(t) = s { Some(t.as_str()) } else { None }
        });
        match first_lit {
            Some(lit) => match source[start..].find(lit) {
                Some(p) => start + p,
                None => return Ok(None),
            },
            None => return Ok(None),
        }
    };

    let mut cursor = match_start;
    let mut captures = Vec::new();
    let mut matched = String::new();

    for (i, segment) in segments.iter().enumerate() {
        match segment {
            Segment::Literal(lit) => {
                if cursor + lit.len() > source.len() {
                    return Ok(None);
                }
                if &source[cursor..cursor + lit.len()] != lit.as_str() {
                    return Ok(None);
                }
                matched.push_str(lit);
                cursor += lit.len();
            }
            Segment::Hole(hole) => {
                let (hole_value, hole_end) = match &hole.kind {
                    HoleKind::Any | HoleKind::Expression => {
                        let next_lit = segments[i + 1..].iter().find_map(|s| {
                            if let Segment::Literal(t) = s { Some(t.as_str()) } else { None }
                        });
                        match next_lit {
                            Some(nl) => match source[cursor..].find(nl) {
                                Some(p) => (&source[cursor..cursor + p], cursor + p),
                                None => return Ok(None),
                            },
                            None => (&source[cursor..], source.len()),
                        }
                    }
                    HoleKind::Ident => {
                        let rest = &source[cursor..];
                        let first = rest.chars().next().unwrap_or('\0');
                        if !first.is_alphabetic() && first != '_' {
                            return Ok(None);
                        }
                        let ident_end = cursor + rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
                        if ident_end == cursor {
                            return Ok(None);
                        }
                        (&source[cursor..ident_end], ident_end)
                    }
                    HoleKind::Number => {
                        let num_end = cursor + source[cursor..].find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').unwrap_or(source[cursor..].len());
                        if num_end == cursor || source[cursor..num_end].trim().parse::<f64>().is_err() {
                            return Ok(None);
                        }
                        (&source[cursor..num_end], num_end)
                    }
                    HoleKind::String => {
                        let trimmed = source[cursor..].trim_start();
                        let quote_start = cursor + (source[cursor..].len() - trimmed.len());
                        if quote_start >= source.len() {
                            return Ok(None);
                        }
                        let quote_char = source.as_bytes()[quote_start];
                        if quote_char != b'"' && quote_char != b'\'' {
                            return Ok(None);
                        }

                        let mut search_from = quote_start + 1;
                        let mut found = None;
                        while let Some(p) = source[search_from..].find(quote_char as char) {
                            let end = search_from + p + 1;
                            let val = &source[quote_start..end];
                            if val.len() >= 2 {
                                found = Some((val, end));
                                break;
                            }
                            search_from = end;
                        }
                        match found {
                            Some(r) => r,
                            None => return Ok(None),
                        }
                    }
                    HoleKind::Balanced => {
                        let trimmed = source[cursor..].trim_start();
                        let content_start = cursor + (source[cursor..].len() - trimmed.len());
                        if content_start >= source.len() {
                            return Ok(None);
                        }
                        let first = source.as_bytes()[content_start] as char;
                        let close = match first {
                            '{' => '}',
                            '[' => ']',
                            '(' => ')',
                            _ => return Ok(None),
                        };

                        let mut depth = 1i32;
                        let mut last_char_end = content_start + 1;
                        for (ch_idx, ch) in source[content_start + 1..].char_indices() {
                            if ch == first { depth += 1; }
                            else if ch == close { depth -= 1; }
                            if depth == 0 {
                                last_char_end = content_start + 1 + ch_idx + ch.len_utf8();
                                break;
                            }
                        }
                        if depth != 0 {
                            return Ok(None);
                        }
                        let val = &source[content_start..last_char_end];
                        (val, last_char_end)
                    }
                };

                if hole_value.is_empty() {
                    return Ok(None);
                }

                captures.push(CapturedHole {
                    name: hole.name.clone(),
                    value: hole_value.to_string(),
                    start: cursor,
                    end: hole_end,
                });
                matched.push_str(hole_value);
                cursor = hole_end;
            }
        }
    }

    if matched.is_empty() {
        return Ok(None);
    }

    Ok(Some(Match {
        pattern: pattern.clone(),
        captures,
        matched_text: matched,
        start: match_start,
        end: cursor,
        line: 0,
        column: 0,
    }))
}

pub fn find_matches_recursive(
    pattern: &Pattern,
    paths: &[String],
) -> Result<Vec<MatchResult>, CogError> {
    let mut all_results = Vec::new();
    for path in paths {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let result = find_matches(pattern, &content, path)?;
        if !result.matches.is_empty() {
            all_results.push(result);
        }
    }
    Ok(all_results)
}

fn line_col(lines: &[String], pos: usize) -> (usize, usize) {
    let mut remaining = pos;
    for (i, line) in lines.iter().enumerate() {
        let line_len = line.len();
        if remaining <= line_len {
            return (i + 1, remaining + 1);
        }
        remaining -= line_len + 1;
    }
    (lines.len(), 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::*;

    fn lit(s: &str) -> Segment { Segment::Literal(s.to_string()) }
    fn hole(name: &str, kind: HoleKind) -> Segment {
        Segment::Hole(Hole { name: name.to_string(), kind })
    }

    fn make_pattern(segments: Vec<Segment>) -> Pattern {
        let original = segments.iter().map(|s| s.to_string()).collect::<String>();
        Pattern { segments, original }
    }

    #[test]
    fn test_literal_match() {
        let p = make_pattern(vec![lit("hello")]);
        let r = find_matches(&p, "hello world", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].matched_text, "hello");
    }

    #[test]
    fn test_literal_no_match() {
        let p = make_pattern(vec![lit("bye")]);
        let r = find_matches(&p, "hello world", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 0);
    }

    #[test]
    fn test_single_hole() {
        let p = make_pattern(vec![lit("let "), hole("x", HoleKind::Any), lit(" = 5")]);
        let r = find_matches(&p, "let x = 5", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "x");
    }

    #[test]
    fn test_hole_captures_value() {
        let p = make_pattern(vec![lit("fn "), hole("name", HoleKind::Ident), lit("()")]);
        let r = find_matches(&p, "fn foo()", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "foo");
    }

    #[test]
    fn test_multi_hole() {
        let p = make_pattern(vec![lit("echo "), hole("a", HoleKind::Any), lit(" | "), hole("b", HoleKind::Any)]);
        let r = find_matches(&p, "echo hello | wc -l", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "hello");
        assert_eq!(r.matches[0].captures[1].value, "wc -l");
    }

    #[test]
    fn test_balanced_hole() {
        let p = make_pattern(vec![lit("if "), hole("cond", HoleKind::Balanced), lit(" {")]);
        let r = find_matches(&p, "if (a && b) {", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
    }

    #[test]
    fn test_ident_hole_rejects_non_ident() {
        let p = make_pattern(vec![lit("let "), hole("x", HoleKind::Ident), lit(" =")]);
        let r = find_matches(&p, "let 123 = 5", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 0);
    }

    #[test]
    fn test_number_hole() {
        let p = make_pattern(vec![lit("x = "), hole("n", HoleKind::Number)]);
        let r = find_matches(&p, "x = 42", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
    }

    #[test]
    fn test_number_hole_rejects_non_number() {
        let p = make_pattern(vec![lit("x = "), hole("n", HoleKind::Number)]);
        let r = find_matches(&p, "x = hello", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 0);
    }

    #[test]
    fn test_string_hole() {
        let p = make_pattern(vec![lit("print("), hole("s", HoleKind::String), lit(")")]);
        let r = find_matches(&p, "print(\"hello\")", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
    }

    #[test]
    fn test_multiple_matches() {
        let p = make_pattern(vec![lit("x")]);
        let r = find_matches(&p, "x x x", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 3);
    }

    #[test]
    fn test_empty_input() {
        let p = make_pattern(vec![lit("x")]);
        let r = find_matches(&p, "", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 0);
    }

    #[test]
    fn test_match_at_start() {
        let p = make_pattern(vec![lit("fn "), hole("name", HoleKind::Ident)]);
        let r = find_matches(&p, "fn main() { }", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "main");
    }

    #[test]
    fn test_file_path() {
        let p = make_pattern(vec![lit("hello")]);
        let r = find_matches(&p, "hello", "src/main.rs").unwrap();
        assert_eq!(r.file_path, "src/main.rs");
    }

    #[test]
    fn test_recursive_matches() {
        let dir = std::env::temp_dir().join("cog_test_recursive");
        let _ = std::fs::create_dir_all(&dir);
        let f1 = dir.join("a.rs");
        let f2 = dir.join("b.rs");
        std::fs::write(&f1, "fn hello() {}").unwrap();
        std::fs::write(&f2, "fn world() {}").unwrap();

        let p = make_pattern(vec![lit("fn "), hole("name", HoleKind::Ident)]);
        let paths = vec![f1.to_string_lossy().to_string(), f2.to_string_lossy().to_string()];
        let results = find_matches_recursive(&p, &paths).unwrap();
        assert_eq!(results.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_hole_at_end_no_literal_after() {
        let p = make_pattern(vec![lit("return "), hole("val", HoleKind::Any)]);
        let r = find_matches(&p, "return 42", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "42");
    }

    #[test]
    fn test_balanced_nested() {
        let p = make_pattern(vec![hole("body", HoleKind::Balanced)]);
        let r = find_matches(&p, "{ a { b } c }", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "{ a { b } c }");
    }

    #[test]
    fn test_pattern_properties() {
        let p = make_pattern(vec![lit("fn "), hole("x", HoleKind::Any), lit("()")]);
        assert!(p.has_holes());
        assert!(!p.is_literal());
        assert_eq!(p.hole_names(), vec!["x"]);

        let p2 = make_pattern(vec![lit("hello")]);
        assert!(!p2.has_holes());
        assert!(p2.is_literal());
    }

    #[test]
    fn test_line_column_tracking() {
        let p = make_pattern(vec![lit("bar")]);
        let source = "foo\nbar\nbaz";
        let r = find_matches(&p, source, "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].line, 2);
        assert_eq!(r.matches[0].column, 1);
    }

    #[test]
    fn test_no_match_for_empty_pattern() {
        let p = make_pattern(vec![]);
        let r = find_matches(&p, "hello", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 0);
    }

    #[test]
    fn test_pattern_with_only_hole() {
        let p = make_pattern(vec![hole("x", HoleKind::Any)]);
        let r = find_matches(&p, "hello world", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "hello world");
    }

    #[test]
    fn test_match_unicode() {
        let p = make_pattern(vec![lit("λ"), hole("x", HoleKind::Any)]);
        let r = find_matches(&p, "λx. x + 1", "test.txt").unwrap();
        assert_eq!(r.matches.len(), 1);
        assert_eq!(r.matches[0].captures[0].value, "x. x + 1");
    }
}
