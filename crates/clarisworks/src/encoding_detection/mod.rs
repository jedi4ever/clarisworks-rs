//! Guessing a document's text encoding from its text bytes. ClarisWorks
//! never stores it (ADR 0007); the evidence and the corpus results are in
//! `docs/format/text-encoding.md` and ADR 0010.

mod single_byte;

use crate::{Document, Encoding, TokenKind};
use serde::Serialize;

/// What the caller asked for: one encoding, or detection per document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum EncodingChoice {
    /// Use [`Document::detect_encoding`].
    #[default]
    Auto,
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
    /// The most likely encoding of the document's text: Shift-JIS when
    /// the high bytes decode cleanly to Japanese characters, Windows-1252
    /// when its letters and punctuation fit the text better than Mac
    /// Roman's, else Mac Roman (also for pure ASCII).
    #[must_use]
    pub fn detect_encoding(&self) -> Encoding {
        let samples: Vec<&[u8]> = self.text_samples().collect();
        if looks_like_shift_jis(&samples) {
            Encoding::ShiftJis
        } else if single_byte::prefers_windows_1252(&samples) {
            Encoding::Windows1252
        } else {
            Encoding::MacRoman
        }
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

/// Every sample decodes without error, at least two thirds of the
/// non-ASCII characters are kana, kanji or full-width forms, and at least
/// two (and a quarter) of the double-byte pairs have a high trail byte.
/// Mac Roman text fails this: an accented letter followed by a space is
/// an invalid pair, one followed by an ASCII letter makes a pair with a
/// low trail byte ("Cat\x8egorie"), and its quotes and symbols
/// (0xa1–0xdf) decode to half-width katakana, which do not count.
fn looks_like_shift_jis(samples: &[&[u8]]) -> bool {
    let (mut japanese, mut other) = (0usize, 0usize);
    let (mut pairs, mut high_pairs) = (0usize, 0usize);
    for sample in samples {
        let (text, had_errors) = encoding_rs::SHIFT_JIS.decode_without_bom_handling(sample);
        if had_errors {
            return false;
        }
        for c in text.chars().filter(|c| !c.is_ascii()) {
            if is_japanese(c) {
                japanese += 1;
            } else {
                other += 1;
            }
        }
        let (all, high) = double_byte_pairs(sample);
        pairs += all;
        high_pairs += high;
    }
    japanese >= 2 * other.max(1) && high_pairs >= 2 && high_pairs * 4 >= pairs
}

/// Counts Shift-JIS lead bytes (0x81–0x9f, 0xe0–0xfc) with the byte after
/// them, and how many of those trail bytes are 0x80 or above.
fn double_byte_pairs(sample: &[u8]) -> (usize, usize) {
    let (mut pairs, mut high) = (0, 0);
    let mut at = 0;
    while at + 1 < sample.len() {
        if matches!(sample[at], 0x81..=0x9f | 0xe0..=0xfc) {
            pairs += 1;
            high += usize::from(sample[at + 1] >= 0x80);
            at += 2;
        } else {
            at += 1;
        }
    }
    (pairs, high)
}

/// CJK punctuation, hiragana, katakana, kanji and full-width forms.
fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}' | '\u{ff01}'..='\u{ff60}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_japanese_text() {
        let text: &[u8] = b"\x81\x73\x8e\xd0\x96\xbc\x81\x74 FAX"; // 《社名》 FAX
        assert!(looks_like_shift_jis(&[text]));
    }

    #[test]
    fn mac_roman_accents_and_quotes_are_not_japanese() {
        let samples: [&[u8]; 3] = [b"caf\x8e au lait", b"\xd2quoted\xd3", b"student\xd5s"];
        assert!(!looks_like_shift_jis(&samples));
    }

    #[test]
    fn accents_before_ascii_letters_are_not_japanese() {
        let samples: [&[u8]; 3] = [b"Cat\x8egorie", b"Coordonn\x8es", b"effectu\x8es :"];
        assert!(!looks_like_shift_jis(&samples));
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
