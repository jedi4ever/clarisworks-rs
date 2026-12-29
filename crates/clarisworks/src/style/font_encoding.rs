//! Which character set a font's text bytes are in. ClarisWorks stores text
//! as single bytes (or Shift-JIS pairs) in the encoding of the run's font,
//! so a symbol font or a Japanese font changes how bytes map to characters.
//!
//! Two sources of evidence:
//! - the font number: Mac font family numbers from 0x4000 on belong to a
//!   non-Roman script, 512 numbers per script, script code =
//!   (number − 0x4000) / 512 + 1 (Inside Macintosh: Text, Script Manager;
//!   1 Japanese, 2 traditional Chinese, 3 Korean, 7 Cyrillic, 25 simplified
//!   Chinese). libmwaw treats the v4–6 value 0x4000 as Japanese
//!   (`ClarisWksStyleManager::readFontNames`). Corpus: the Japanese v2 files
//!   use 0x4101, 0x4140, 0x4142.
//! - the font name: libmwaw `MWAWFontConverter` gives Symbol, Zapf Dingbats,
//!   Wingdings their own tables, sends Osaka (and the Osaka-like families
//!   listed below) through Shift-JIS and a few named fonts through Cyrillic.
//!
//! Layout and table in `docs/format/styles.md` (Font encodings).

use serde::Serialize;

/// The character set a font implies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FontEncoding {
    /// The document's normal encoding (Mac Roman for Mac files).
    Roman,
    /// Adobe Symbol (Greek and math glyphs on Roman byte values).
    Symbol,
    /// Zapf Dingbats symbols.
    ZapfDingbats,
    /// Wingdings symbols.
    Wingdings,
    /// Shift-JIS text.
    Japanese,
    /// Mac Cyrillic text.
    Cyrillic,
    /// Another Mac script, by Script Manager code (2 traditional Chinese,
    /// 3 Korean, 25 simplified Chinese, …).
    MacScript(u16),
}

const FIRST_SCRIPT_FONT: u16 = 0x4000;
const FONTS_PER_SCRIPT: u16 = 512;
/// End of the script ranges (32 scripts). Corpus: 89 v5–6 font entries
/// store 0xffff, which is no font number, so it must not count as a script.
const END_SCRIPT_FONTS: u16 = 0x8000;
const JAPANESE: u16 = 1;
const CYRILLIC: u16 = 7;

/// Families libmwaw maps to Osaka, hence Shift-JIS.
const JAPANESE_NAMES: [&[u8]; 9] = [
    b"Osaka",
    b"Osaka Tohaba",
    b"Heisei Mincho",
    b"Heisei KakuGothic",
    b"Hiragino KakuGothic ProN W3",
    b"Hiragino MaruGo W3",
    b"Hiragino MaruGo W4",
    b"Hiragino MaruGo W6",
    b"Hiragino Kakugo W3",
];

/// Fonts libmwaw decodes as Cyrillic.
const CYRILLIC_NAMES: [&[u8]; 6] = [
    b"APC Courier",
    b"Baston CYR",
    b"Latinskij",
    b"Priamoj",
    b"Priamoj Prop",
    b"Sistemnyj",
];

/// The encoding implied by a font's number and (when known) its name.
/// The script range of the number wins over the name.
#[must_use]
pub fn font_encoding(number: u16, name: Option<&[u8]>) -> FontEncoding {
    if (FIRST_SCRIPT_FONT..END_SCRIPT_FONTS).contains(&number) {
        return match (number - FIRST_SCRIPT_FONT) / FONTS_PER_SCRIPT + 1 {
            JAPANESE => FontEncoding::Japanese,
            CYRILLIC => FontEncoding::Cyrillic,
            script => FontEncoding::MacScript(script),
        };
    }
    let Some(name) = name else {
        return FontEncoding::Roman;
    };
    match name {
        b"Symbol" => FontEncoding::Symbol,
        b"Zapf Dingbats" => FontEncoding::ZapfDingbats,
        b"Wingdings" => FontEncoding::Wingdings,
        _ if JAPANESE_NAMES.contains(&name) || name.starts_with(b"Hiragino Kakugo") => FontEncoding::Japanese,
        _ if CYRILLIC_NAMES.contains(&name) => FontEncoding::Cyrillic,
        _ => FontEncoding::Roman,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_ranges_of_the_font_number() {
        assert_eq!(font_encoding(0x4000, None), FontEncoding::Japanese);
        assert_eq!(font_encoding(0x4142, Some(b"Helvetica")), FontEncoding::Japanese);
        assert_eq!(font_encoding(0x4200, None), FontEncoding::MacScript(2));
        assert_eq!(font_encoding(0x4000 + 6 * 512, None), FontEncoding::Cyrillic);
        assert_eq!(font_encoding(0xffff, Some(b"Symbol")), FontEncoding::Symbol);
    }

    #[test]
    fn symbol_and_named_fonts() {
        assert_eq!(font_encoding(23, Some(b"Symbol")), FontEncoding::Symbol);
        assert_eq!(
            font_encoding(13, Some(b"Zapf Dingbats")),
            FontEncoding::ZapfDingbats
        );
        assert_eq!(font_encoding(21, Some(b"Osaka")), FontEncoding::Japanese);
        assert_eq!(font_encoding(21, Some(b"Latinskij")), FontEncoding::Cyrillic);
        assert_eq!(font_encoding(21, Some(b"Helvetica")), FontEncoding::Roman);
        assert_eq!(font_encoding(21, None), FontEncoding::Roman);
    }
}
