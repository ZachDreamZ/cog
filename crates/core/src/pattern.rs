use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum HoleKind {
    Any,
    Ident,
    String,
    Number,
    Expression,
    Balanced,
}

impl HoleKind {
    pub fn from_name(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "ident" | "id" => HoleKind::Ident,
            "str" | "string" => HoleKind::String,
            "num" | "number" | "int" => HoleKind::Number,
            "expr" | "expression" => HoleKind::Expression,
            "balanced" | "bal" | "" => HoleKind::Balanced,
            _ => HoleKind::Any,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    pub name: String,
    pub kind: HoleKind,
}

impl fmt::Display for Hole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            HoleKind::Any => write!(f, ":[{}]", self.name),
            HoleKind::Ident => write!(f, ":[{}:ident]", self.name),
            HoleKind::String => write!(f, ":[{}:str]", self.name),
            HoleKind::Number => write!(f, ":[{}:num]", self.name),
            HoleKind::Expression => write!(f, ":[{}:expr]", self.name),
            HoleKind::Balanced => write!(f, ":[[{}]]", self.name),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    Literal(String),
    Hole(Hole),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub segments: Vec<Segment>,
    pub original: String,
}

impl Pattern {
    pub fn has_holes(&self) -> bool {
        self.segments.iter().any(|s| matches!(s, Segment::Hole(_)))
    }

    pub fn hole_names(&self) -> Vec<&str> {
        self.segments.iter().filter_map(|s| {
            if let Segment::Hole(h) = s { Some(h.name.as_str()) } else { None }
        }).collect()
    }

    pub fn is_literal(&self) -> bool {
        self.segments.iter().all(|s| matches!(s, Segment::Literal(_)))
    }

    pub fn literal_text(&self) -> String {
        self.segments.iter().map(|s| match s {
            Segment::Literal(t) => t.clone(),
            Segment::Hole(h) => h.to_string(),
        }).collect()
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.original)
    }
}

impl fmt::Display for Segment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Segment::Literal(t) => write!(f, "{t}"),
            Segment::Hole(h) => write!(f, "{h}"),
        }
    }
}
