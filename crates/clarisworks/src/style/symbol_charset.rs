//! The Adobe Symbol font's character set: Greek letters and mathematical
//! signs on Roman byte values (`a` is α, `-` is −). Text in a Symbol run
//! is decoded with this table instead of the document encoding.
//! Source: Apple's Symbol mapping, `MAPPINGS/VENDORS/APPLE/SYMBOL.TXT` on
//! unicode.org (its 0xe2–0xe4 sans-serif variants are given without the
//! variant tag); libmwaw `MWAWFontConverter` also gives Symbol its own
//! table. Corpus: 8 private documents with Symbol runs match libmwaw.

/// Decodes one Symbol-font byte; `None` for control bytes and the bytes
/// the font leaves empty (0x7f–0x9f, 0xff).
#[must_use]
pub fn symbol_char(byte: u8) -> Option<char> {
    let (row, column) = match byte {
        0x20..=0x7e => (usize::from(byte - 0x20) / 16, usize::from(byte % 16)),
        0xa0..=0xfe => (usize::from(byte - 0xa0) / 16 + 6, usize::from(byte % 16)),
        _ => return None,
    };
    SYMBOL_ROWS[row].chars().nth(column)
}

/// 16 characters per row: 0x20–0x7f, then 0xa0–0xff (0x7f and 0xff are
/// empty and never read).
const SYMBOL_ROWS: [&str; 12] = [
    " !∀#∃%&∍()∗+,−./",                // 0x20
    "0123456789:;<=>?",                // 0x30
    "≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟ",                // 0x40
    "ΠΘΡΣΤΥςΩΞΨΖ[∴]⊥_",                // 0x50
    "\u{f8e5}αβχδεφγηιϕκλμνο",         // 0x60
    "πθρστυϖωξψζ{|}∼\u{fffd}",         // 0x70
    "€ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓",                // 0xa0
    "°±″≥×∝∂•÷≠≡≈…⏐⎯↵",                // 0xb0
    "ℵℑℜ℘⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉",                // 0xc0
    "∠∇®©™∏√⋅¬∧∨⇔⇐⇑⇒⇓",                // 0xd0
    "◊〈®©™∑⎛⎜⎝⎡⎢⎣⎧⎨⎩⎪",               // 0xe0
    "\u{f8ff}〉∫⌠⎮⌡⎞⎟⎠⎤⎥⎦⎫⎬⎭\u{fffd}", // 0xf0
];

/// Decodes Symbol-font text; bytes without a Symbol character go through
/// `fallback` (the document encoding).
#[must_use]
pub fn decode_symbol(bytes: &[u8], fallback: impl Fn(&[u8]) -> String) -> String {
    let mut out = String::new();
    for byte in bytes {
        match symbol_char(*byte) {
            Some(c) => out.push(c),
            None => out.push_str(&fallback(std::slice::from_ref(byte))),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greek_letters_and_math_signs() {
        let mac = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        assert_eq!(decode_symbol(b"a-b=p", mac), "α−β=π");
        assert_eq!(decode_symbol(b"\xa3\xb3\xc6\xe5", mac), "≤≥∅∑");
        assert_eq!(symbol_char(b'W'), Some('Ω'));
        assert_eq!(symbol_char(0x0d), None);
        assert_eq!(symbol_char(0x90), None);
        assert_eq!(symbol_char(0xff), None);
    }

    #[test]
    fn bytes_without_a_symbol_go_to_the_fallback() {
        let marked = |b: &[u8]| format!("<{:02x}>", b[0]);
        assert_eq!(decode_symbol(b"a\xffb", marked), "\u{3b1}<ff>\u{3b2}");
    }
}
