pub mod error;
pub mod pattern;
pub mod matcher;

pub use error::CogError;
pub use pattern::{Pattern, Hole, HoleKind, Segment};
pub use matcher::{Match, MatchResult, CapturedHole, find_matches, find_matches_recursive};
