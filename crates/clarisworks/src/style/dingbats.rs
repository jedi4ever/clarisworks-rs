//! Text in the Zapf Dingbats and Wingdings fonts: their bytes are pictographs, not letters
//! (`n` is ■ in Zapf Dingbats, `J` is ☺ in Wingdings). Runs in these fonts are decoded with
//! the font's own table, as Symbol runs are (`symbol_charset.rs`); libmwaw's
//! `MWAWFontConverter` does the same. Tables and their sources: `dingbat_tables.rs`.
//! Corpus: no public or private document uses either font, so the tables are checked
//! against their published sources only (synthetic tests below).

use super::dingbat_tables::{WINGDINGS, ZAPF_DINGBATS};
use super::{symbol_char, FontEncoding};

/// One byte of a run in a symbol-like font (Symbol, Zapf Dingbats, Wingdings); `None` for
/// other encodings, control bytes and the bytes the font leaves empty.
#[must_use]
pub fn font_char(encoding: FontEncoding, byte: u8) -> Option<char> {
    let table = match encoding {
        FontEncoding::Symbol => return symbol_char(byte),
        FontEncoding::ZapfDingbats => &ZAPF_DINGBATS,
        FontEncoding::Wingdings => &WINGDINGS,
        _ => return None,
    };
    let code = *table.get(usize::from(byte.checked_sub(0x20)?))?;
    (code != 0).then(|| char::from_u32(code)).flatten()
}

/// True for the fonts [`font_char`] has a table for.
#[must_use]
pub fn has_own_charset(encoding: FontEncoding) -> bool {
    matches!(
        encoding,
        FontEncoding::Symbol | FontEncoding::ZapfDingbats | FontEncoding::Wingdings
    )
}

/// Decodes text in a symbol-like font; bytes without a character go through `fallback`
/// (the document encoding).
#[must_use]
pub fn decode_font_text(encoding: FontEncoding, bytes: &[u8], fallback: impl Fn(&[u8]) -> String) -> String {
    let mut out = String::new();
    for byte in bytes {
        match font_char(encoding, *byte) {
            Some(c) => out.push(c),
            None => out.push_str(&fallback(std::slice::from_ref(byte))),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mac(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    #[test]
    fn zapf_dingbats_follow_apples_table() {
        let z = FontEncoding::ZapfDingbats;
        assert_eq!(decode_font_text(z, b"!n4", mac), "\u{2701}\u{25a0}\u{2714}");
        assert_eq!(font_char(z, 0xa1), Some('\u{2761}'));
        assert_eq!(font_char(z, 0x80), Some('\u{2768}'));
        assert_eq!(font_char(z, 0x7f), None);
        assert_eq!(font_char(z, 0x0d), None);
        assert_eq!(decode_font_text(z, b"\r", mac), "\r");
    }

    #[test]
    fn wingdings_follow_the_unicode_equivalents() {
        let w = FontEncoding::Wingdings;
        assert_eq!(decode_font_text(w, b"J\"", mac), "\u{263a}\u{2702}");
        assert_eq!(font_char(w, b'!'), Some('\u{1f589}'));
        assert_eq!(font_char(w, 0xff), None);
    }

    #[test]
    fn symbol_goes_through_its_own_table_and_others_have_none() {
        assert_eq!(font_char(FontEncoding::Symbol, b'a'), Some('α'));
        assert_eq!(font_char(FontEncoding::Roman, b'a'), None);
        assert!(has_own_charset(FontEncoding::Wingdings) && !has_own_charset(FontEncoding::Japanese));
    }
}
