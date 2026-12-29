//! Why rendering failed.

use std::fmt;

/// A rendering failure (parsing errors are reported by `clarisworks::parse` before this).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// A bundled font could not be parsed.
    Fonts,
    /// The PDF library rejected the content.
    Pdf(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Fonts => write!(f, "a bundled font could not be read"),
            RenderError::Pdf(message) => write!(f, "PDF writer: {message}"),
        }
    }
}

impl std::error::Error for RenderError {}
