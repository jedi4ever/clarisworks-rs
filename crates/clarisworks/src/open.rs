//! The one-call entry points of the high-level flow (ADR 0038): [`open`] a file by path,
//! [`open_bytes`] for bytes you already hold, both under [`Limits::default`], and
//! [`open_with`] for other caps. [`Error`] says what went wrong.

use crate::{parse_with, Document, LimitExceeded, LimitKind, LimitedParseError, Limits, ParseError};
use std::fmt;
use std::path::Path;

/// Why [`open`], [`open_with`] or [`open_bytes`] returned no document.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be read.
    Io(std::io::Error),
    /// Not a ClarisWorks file, or its header is unusable.
    Parse(ParseError),
    /// The file passed one of the caps in [`Limits`].
    Limit(LimitExceeded),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "cannot read the file: {err}"),
            Error::Parse(err) => err.fmt(f),
            Error::Limit(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            Error::Parse(err) => Some(err),
            Error::Limit(err) => Some(err),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<LimitedParseError> for Error {
    fn from(err: LimitedParseError) -> Self {
        match err {
            LimitedParseError::Parse(err) => Error::Parse(err),
            LimitedParseError::Limit(err) => Error::Limit(err),
        }
    }
}

/// Reads and parses the file at `path` under [`Limits::default`]: the safe way to open any
/// file, including ones from other people.
///
/// ```
/// let doc = clarisworks::open("tests/fixtures/hello.cwk")?;
/// assert!(doc.text().starts_with("Hello from ClarisWorks."));
/// # Ok::<(), clarisworks::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::Io`] when the file cannot be read, [`Error::Parse`] when it is not a ClarisWorks
/// file, [`Error::Limit`] when it passes a cap (the file size is checked before reading).
pub fn open(path: impl AsRef<Path>) -> Result<Document, Error> {
    open_with(path, &Limits::default())
}

/// [`open`] with other caps, e.g. a smaller `max_file_bytes` for a server.
///
/// # Errors
///
/// As [`open`].
pub fn open_with(path: impl AsRef<Path>, limits: &Limits) -> Result<Document, Error> {
    let path = path.as_ref();
    let size = usize::try_from(std::fs::metadata(path)?.len()).unwrap_or(usize::MAX);
    limits.check(LimitKind::FileBytes, size)?;
    Ok(parse_with(&std::fs::read(path)?, limits)?)
}

/// Parses `bytes` under [`Limits::default`]: [`crate::parse_with`] in one call, with the
/// error of [`open`].
///
/// # Errors
///
/// [`Error::Parse`] or [`Error::Limit`], as [`open`].
pub fn open_bytes(bytes: &[u8]) -> Result<Document, Error> {
    Ok(parse_with(bytes, &Limits::default())?)
}

impl From<LimitExceeded> for Error {
    fn from(err: LimitExceeded) -> Self {
        Error::Limit(err)
    }
}
