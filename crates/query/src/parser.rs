use cog_core::pattern::{Hole, HoleKind, Pattern, Segment};
use cog_core::error::CogError;

pub fn parse_pattern(input: &str) -> Result<Pattern, CogError> {
    let original = input.to_string();
    if input.is_empty() {
        return Ok(Pattern { segments: vec![], original });
    }

    let mut segments = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut literal_start = 0;

    while i < len {
        if chars[i] == ':' && i + 1 < len && chars[i + 1] == '[' {
            if i > literal_start {
                let lit: String = chars[literal_start..i].iter().collect();
                segments.push(Segment::Literal(lit));
            }

            i += 2;
            if i < len && chars[i] == '[' {
                i += 1;
                let (hole, end) = parse_hole(&chars, i, ']', ']')?;
                i = end + 1;
                if i < len && chars[i] == ']' {
                    i += 1;
                } else {
                    return Err(CogError::Parse {
                        message: "expected ]] to close balanced hole".into(),
                        position: Some(i),
                    });
                }
                segments.push(Segment::Hole(Hole { name: hole.name, kind: HoleKind::Balanced }));
            } else {
                let (hole, end) = parse_hole(&chars, i, ']', ':')?;
                i = end + 1;
                segments.push(Segment::Hole(hole));
            }
            literal_start = i;
        } else if chars[i] == ':' && i + 1 < len && chars[i + 1] == ':' {
            i += 2;
        } else {
            i += 1;
        }
    }

    if literal_start < len {
        let lit: String = chars[literal_start..].iter().collect();
        if !lit.is_empty() {
            segments.push(Segment::Literal(lit));
        }
    }

    if segments.is_empty() {
        segments.push(Segment::Literal(input.to_string()));
    }

    Ok(Pattern { segments, original })
}

fn parse_hole(chars: &[char], start: usize, end_char: char, type_sep: char) -> Result<(Hole, usize), CogError> {
    let mut name = String::new();
    let mut kind_str = String::new();
    let mut i = start;
    let mut found_sep = false;

    while i < chars.len() && chars[i] != end_char {
        if chars[i] == type_sep && !found_sep {
            found_sep = true;
            i += 1;
            continue;
        }
        if found_sep {
            kind_str.push(chars[i]);
        } else {
            name.push(chars[i]);
        }
        i += 1;
    }

    if i >= chars.len() && end_char != ']' {
        return Err(CogError::Parse {
            message: format!("unterminated hole, expected '{end_char}'"),
            position: Some(start),
        });
    }

    if name.is_empty() && kind_str.is_empty() {
        return Err(CogError::Parse {
            message: "empty hole name".into(),
            position: Some(start),
        });
    }

    let kind = if kind_str.is_empty() {
        HoleKind::Any
    } else {
        HoleKind::from_name(&kind_str)
    };

    if name.is_empty() {
        name = "_".to_string();
    }

    Ok((Hole { name, kind }, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_pattern() {
        let p = parse_pattern("hello world").unwrap();
        assert_eq!(p.segments.len(), 1);
        assert!(p.is_literal());
    }

    #[test]
    fn test_simple_hole() {
        let p = parse_pattern(":[x]").unwrap();
        assert_eq!(p.segments.len(), 1);
        match &p.segments[0] {
            Segment::Hole(h) => {
                assert_eq!(h.name, "x");
                assert_eq!(h.kind, HoleKind::Any);
            }
            _ => panic!("expected hole"),
        }
    }

    #[test]
    fn test_typed_hole() {
        let p = parse_pattern(":[name:ident]").unwrap();
        match &p.segments[0] {
            Segment::Hole(h) => {
                assert_eq!(h.name, "name");
                assert_eq!(h.kind, HoleKind::Ident);
            }
            _ => panic!("expected hole"),
        }
    }

    #[test]
    fn test_balanced_hole() {
        let p = parse_pattern(":[[body]]").unwrap();
        match &p.segments[0] {
            Segment::Hole(h) => {
                assert_eq!(h.name, "body");
                assert_eq!(h.kind, HoleKind::Balanced);
            }
            _ => panic!("expected hole"),
        }
    }

    #[test]
    fn test_mixed_pattern() {
        let p = parse_pattern("fn :[name](:[args]) -> :[ret]").unwrap();
        assert_eq!(p.segments.len(), 6);
        assert!(p.has_holes());
        match &p.segments[1] {
            Segment::Hole(h) => assert_eq!(h.name, "name"),
            _ => panic!("expected hole at index 1"),
        }
    }

    #[test]
    fn test_empty_pattern() {
        let p = parse_pattern("").unwrap();
        assert!(p.segments.is_empty());
    }

    #[test]
    fn test_colon_not_hole() {
        let p = parse_pattern("::std").unwrap();
        assert_eq!(p.segments.len(), 1);
    }

    #[test]
    fn test_hole_with_number_kind() {
        let p = parse_pattern("wait(:[secs:num])").unwrap();
        assert_eq!(p.segments.len(), 3);
        match &p.segments[1] {
            Segment::Hole(h) => {
                assert_eq!(h.name, "secs");
                assert_eq!(h.kind, HoleKind::Number);
            }
            _ => panic!("expected hole at index 1"),
        }
    }

    #[test]
    fn test_unnamed_hole_is_ident_name() {
        let p = parse_pattern(":[ident]").unwrap();
        match &p.segments[0] {
            Segment::Hole(h) => {
                assert_eq!(h.name, "ident");
                assert_eq!(h.kind, HoleKind::Any);
            }
            _ => panic!("expected hole"),
        }
    }

    #[test]
    fn test_literal_with_colon() {
        let p = parse_pattern("C:\\path").unwrap();
        assert_eq!(p.segments.len(), 1);
    }
}
