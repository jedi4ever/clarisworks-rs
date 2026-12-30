//! Guessing a document's text encoding from its text bytes. ClarisWorks
//! never stores it (ADR 0007); the evidence and the corpus results are in
//! `docs/format/text-encoding.md` and ADR 0010.

mod shift_jis;
mod single_byte;

use crate::style::font_encoding;
use crate::{Document, Encoding, FontEncoding, TokenKind};
use serde::Serialize;
use shift_jis::looks_like_shift_jis;

/// What the caller asked for: one encoding, or detection per document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum EncodingChoice {
    /// Use [`Document::detect_encoding`].
    #[default]
    Auto,
    /// Use this encoding for every document.
    Fixed(Encoding),
}

impl EncodingChoice {
    /// `auto` or any name [`Encoding::from_name`] knows.
    #[must_use]
    pub fn from_name(name: &str) -> Option<EncodingChoice> {
        if name.eq_ignore_ascii_case("auto") {
            return Some(EncodingChoice::Auto);
        }
        Encoding::from_name(name).map(EncodingChoice::Fixed)
    }

    /// The encoding to use for `document`.
    #[must_use]
    pub fn resolve(self, document: &Document) -> Encoding {
        match self {
            EncodingChoice::Auto => document.detect_encoding(),
            EncodingChoice::Fixed(encoding) => encoding,
        }
    }
}

impl Document {
    /// The most likely encoding of the document's text: Shift-JIS when a
    /// Japanese font is present and the high bytes decode cleanly to
    /// Japanese characters, Windows-1252 when its letters and punctuation
    /// fit the text clearly better than Mac Roman's, else Mac Roman (also
    /// for pure ASCII).
    #[must_use]
    pub fn detect_encoding(&self) -> Encoding {
        let samples: Vec<&[u8]> = self.text_samples().collect();
        choose_encoding(&samples, self.has_japanese_font())
    }

    /// A text run or the font table names a Japanese font (Osaka, a
    /// font number in the Japanese script range, …).
    fn has_japanese_font(&self) -> bool {
        let in_runs = self
            .text_frames
            .iter()
            .flat_map(|f| &f.runs)
            .any(|run| self.font_encoding_hint(run.font_id) == Some(FontEncoding::Japanese));
        in_runs
            || self
                .fonts
                .iter()
                .any(|font| font_encoding(font.id, Some(&font.name)) == FontEncoding::Japanese)
    }

    /// Every frame's text and every merge-field name.
    fn text_samples(&self) -> impl Iterator<Item = &[u8]> {
        let names = self
            .text_frames
            .iter()
            .flat_map(|f| &f.tokens)
            .filter_map(|t| match &t.kind {
                TokenKind::Field { name } => Some(name.as_slice()),
                _ => None,
            });
        self.text_frames.iter().map(|f| f.text.as_slice()).chain(names)
    }
}

/// Shift-JIS needs a Japanese font as well as Japanese-looking bytes:
/// without the font test, 3 of 1367 Dutch Mac Roman documents were read
/// as Shift-JIS (`docs/DEAD-ENDS.md`).
fn choose_encoding(samples: &[&[u8]], japanese_font: bool) -> Encoding {
    if japanese_font && looks_like_shift_jis(samples) {
        Encoding::ShiftJis
    } else if single_byte::prefers_windows_1252(samples) {
        Encoding::Windows1252
    } else {
        Encoding::MacRoman
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_bytes_need_a_japanese_font() {
        let text: &[u8] = b"\x81\x73\x8e\xd0\x96\xbc\x81\x74 FAX"; // 《社名》 FAX
        assert_eq!(choose_encoding(&[text], true), Encoding::ShiftJis);
        assert_ne!(choose_encoding(&[text], false), Encoding::ShiftJis);
    }

    #[test]
    fn windows_letters_choose_windows_1252() {
        assert_eq!(
            choose_encoding(&[b"caf\xe9 cr\xe8me"], false),
            Encoding::Windows1252
        );
        assert_eq!(choose_encoding(&[b"caf\x8e"], false), Encoding::MacRoman);
    }

    #[test]
    fn parses_auto_and_fixed_choices() {
        assert_eq!(EncodingChoice::from_name("AUTO"), Some(EncodingChoice::Auto));
        assert_eq!(
            EncodingChoice::from_name("cp1252"),
            Some(EncodingChoice::Fixed(Encoding::Windows1252))
        );
        assert_eq!(EncodingChoice::from_name("ebcdic"), None);
    }
}
