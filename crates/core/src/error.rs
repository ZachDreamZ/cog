use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum CogError {
    Io(io::Error, Option<PathBuf>),
    Parse { message: String, position: Option<usize> },
    Match(String),
    Transform { message: String, file: Option<PathBuf> },
    GlobPattern(String),
    Walk(String),
}

impl fmt::Display for CogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CogError::Io(e, Some(path)) => write!(f, "I/O error for {}: {e}", path.display()),
            CogError::Io(e, None) => write!(f, "I/O error: {e}"),
            CogError::Parse { message, position } => {
                if let Some(pos) = position {
                    write!(f, "parse error at position {pos}: {message}")
                } else {
                    write!(f, "parse error: {message}")
                }
            }
            CogError::Match(msg) => write!(f, "match error: {msg}"),
            CogError::Transform { message, file: Some(path) } => {
                write!(f, "transform error for {}: {message}", path.display())
            }
            CogError::Transform { message, file: None } => {
                write!(f, "transform error: {message}")
            }
            CogError::GlobPattern(msg) => write!(f, "invalid glob pattern: {msg}"),
            CogError::Walk(msg) => write!(f, "walk error: {msg}"),
        }
    }
}

impl std::error::Error for CogError {}

impl From<io::Error> for CogError {
    fn from(e: io::Error) -> Self {
        CogError::Io(e, None)
    }
}
