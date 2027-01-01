//! Errors of the Word and Excel exports.

use std::fmt;

/// Why an export failed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OfficeError {
    /// A bundled font failed to load (tested, so never in a release build).
    Fonts,
    /// The document holds no spreadsheet or database to write as XLSX.
    NoTables,
    /// The ZIP package or the XLSX writer failed.
    Package(String),
}

impl fmt::Display for OfficeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OfficeError::Fonts => f.write_str("a bundled font failed to load"),
            OfficeError::NoTables => {
                f.write_str("the document has no spreadsheet or database to write as XLSX")
            }
            OfficeError::Package(message) => write!(f, "could not write the file: {message}"),
        }
    }
}

impl std::error::Error for OfficeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_say_what_failed() {
        assert!(OfficeError::NoTables.to_string().contains("no spreadsheet"));
        assert!(OfficeError::Fonts.to_string().contains("font"));
        assert!(OfficeError::Package("x".into()).to_string().ends_with(": x"));
    }
}
