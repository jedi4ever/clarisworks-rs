//! The "Math" font's characters: double-struck set letters and a few math signs on Roman
//! byte values (`R` is ℝ). Generation 1–3 files name fonts by Mac font number; number 201
//! is the font libmwaw calls "Math" (its `mwaw2raw` output for libmwaw-regression
//! `1.0/dev15-4`, which has no font table). The table is libmwaw's (`MWAWFontConverter`),
//! read from `mwaw2text` output by putting each byte 0x21–0xfe in that file's Math run (the
//! probe in `docs/format/styles.md`, Font encodings); only `R` occurs in a real document,
//! the other entries are unverified against AppleWorks. Every other byte is Mac Roman.

use crate::style::{font_name, FontName};
use crate::Generation;

/// The font name that selects this table.
const MATH_FONT: &[u8] = b"Math";
/// The Mac font number libmwaw names "Math" in generation 1–3 files without a font table.
const MATH_FONT_NUMBER: u16 = 201;

/// The bytes the Math font shows differently from Mac Roman.
const MATH_CHARS: [(u8, char); 21] = [
    (b'"', '∪'),
    (b'\'', '∪'),
    (b'(', '∩'),
    (b'+', '≠'),
    (b'1', '⊂'),
    (b'3', '∧'),
    (b'6', '⨯'),
    (b'9', '⊂'),
    (b'C', 'ℂ'),
    (b'D', 'Ⅾ'),
    (b'G', 'Γ'),
    (b'I', 'Ⅰ'),
    (b'N', 'ℕ'),
    (b'R', 'ℝ'),
    (b'Z', 'ℤ'),
    (b'c', 'ɕ'),
    (b'd', 'δ'),
    (b'e', 'ℯ'),
    (b'h', 'ℎ'),
    (b'p', 'ƿ'),
    (b'v', 'ⅴ'),
];

/// One byte of a Math-font run; `None` where the font shows the Mac Roman character.
#[must_use]
pub fn math_char(byte: u8) -> Option<char> {
    MATH_CHARS.iter().find(|(b, _)| *b == byte).map(|(_, c)| *c)
}

/// Whether a run's font is the Math font: named so, or (generations 1–3) Mac font number
/// 201 when the font table does not name that number.
#[must_use]
pub fn is_math_font(fonts: &[FontName], generation: Generation, font_id: u16) -> bool {
    match font_name(fonts, generation, font_id) {
        Some(name) => name == MATH_FONT,
        None => {
            font_id == MATH_FONT_NUMBER
                && matches!(generation, Generation::ClarisWorks1 | Generation::ClarisWorks2To3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_struck_letters_and_roman_elsewhere() {
        assert_eq!(math_char(b'R'), Some('ℝ'));
        assert_eq!(math_char(b'Q'), None);
        assert_eq!(math_char(0xd2), None);
    }

    #[test]
    fn font_201_is_math_only_in_old_files_without_a_name_for_it() {
        assert!(is_math_font(&[], Generation::ClarisWorks1, 201));
        assert!(!is_math_font(&[], Generation::ClarisWorks5, 201));
        assert!(!is_math_font(&[], Generation::ClarisWorks1, 20));
    }
}
