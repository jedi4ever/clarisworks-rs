//! Why rendering failed.

use std::fmt;

/// A rendering failure (parsing errors are reported by `clarisworks::parse` before this).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RenderError {
    /// A bundled font could not be parsed.
    Fonts,
    /// The PDF library rejected the content.
    Pdf(String),
    /// A picture does not decode, or its QuickTime codec has no decoder.
    UndecodablePicture,
    /// The PNG encoder refused the pixels (their length does not match the size).
    Png(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Fonts => write!(f, "a bundled font could not be read"),
            RenderError::Pdf(message) => write!(f, "PDF writer: {message}"),
            RenderError::UndecodablePicture => write!(f, "the picture could not be decoded"),
            RenderError::Png(message) => write!(f, "PNG encoder: {message}"),
        }
    }
}

impl std::error::Error for RenderError {}
