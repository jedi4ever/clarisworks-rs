//! Text encodings. ClarisWorks never stores which one a document uses,
//! so the caller chooses (Mac Roman is right for most Mac files).

use serde::Serialize;

/// A text encoding for the document's bytes (see [`crate::Document::detect_encoding`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum Encoding {
    /// Mac OS Roman: Mac files in western languages (the default).
    #[default]
    MacRoman,
    /// Windows-1252: files written by ClarisWorks for Windows.
    Windows1252,
    /// Shift-JIS: Japanese files.
    ShiftJis,
}

impl Encoding {
    /// Decodes bytes; unmappable bytes become U+FFFD.
    #[must_use]
    pub fn decode(self, bytes: &[u8]) -> String {
        let encoding = match self {
            Encoding::MacRoman => encoding_rs::MACINTOSH,
            Encoding::Windows1252 => encoding_rs::WINDOWS_1252,
            Encoding::ShiftJis => encoding_rs::SHIFT_JIS,
        };
        encoding.decode_without_bom_handling(bytes).0.into_owned()
    }

    /// Parses a command-line name such as `mac-roman`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Encoding> {
        match name.to_ascii_lowercase().replace('_', "-").as_str() {
            "mac-roman" | "macroman" | "mac" => Some(Encoding::MacRoman),
            "windows-1252" | "cp1252" | "win" => Some(Encoding::Windows1252),
            "shift-jis" | "sjis" => Some(Encoding::ShiftJis),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Encoding;

    #[test]
    fn decodes_each_encoding() {
        assert_eq!(Encoding::MacRoman.decode(b"\x8e\xd2\xd3"), "é“”");
        assert_eq!(Encoding::Windows1252.decode(b"\xe9"), "é");
        assert_eq!(Encoding::ShiftJis.decode(b"\x93\xfa\x96\x7b"), "日本");
    }

    #[test]
    fn parses_names() {
        assert_eq!(Encoding::from_name("Shift_JIS"), Some(Encoding::ShiftJis));
        assert_eq!(Encoding::from_name("klingon"), None);
    }
}
