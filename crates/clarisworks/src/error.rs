use std::fmt;

/// Why a file could not be read as a ClarisWorks document.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The file ends before the named structure is complete.
    Truncated {
        /// Bytes the structure needs.
        needed: usize,
        /// Bytes the file has.
        available: usize,
    },
    /// Bytes 4–7 are not the `BOBO` creator signature.
    NotClarisWorks,
    /// The first byte is not a known generation (1–6).
    UnknownGeneration(u8),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Truncated { needed, available } => {
                write!(f, "file is truncated: needs {needed} bytes, has {available}")
            }
            ParseError::NotClarisWorks => write!(f, "missing the BOBO signature"),
            ParseError::UnknownGeneration(byte) => write!(f, "unknown generation byte {byte}"),
        }
    }
}

impl std::error::Error for ParseError {}
