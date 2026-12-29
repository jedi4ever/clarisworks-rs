//! Mac Roman or Windows-1252? Both put ASCII in 0x00–0x7f; they differ
//! in where accented letters and typographic punctuation live (Mac Roman:
//! letters at 0x80–0x9f, quotes at 0xd2–0xd5; Windows-1252: quotes at
//! 0x91–0x94, letters at 0xc0–0xff). Each high byte is scored by how well
//! its character fits its neighbours in each encoding.

use crate::Encoding;

/// Windows-1252 must score strictly higher; ties go to Mac Roman, the
/// encoding of every corpus file (ClarisWorks for Windows also stores Mac
/// Roman text: `docs/format/text-encoding.md`).
pub fn prefers_windows_1252(samples: &[&[u8]]) -> bool {
    let (mut mac, mut windows) = (0i64, 0i64);
    for sample in samples {
        mac += score(sample, Encoding::MacRoman);
        windows += score(sample, Encoding::Windows1252);
    }
    windows > mac
}

fn score(sample: &[u8], encoding: Encoding) -> i64 {
    let mut total = 0;
    for (at, &byte) in sample.iter().enumerate() {
        if byte < 0x80 {
            continue;
        }
        let before = at.checked_sub(1).and_then(|i| sample.get(i)).copied();
        let after = sample.get(at + 1).copied();
        total += fit(decode_byte(byte, encoding), before, after);
    }
    total
}

fn decode_byte(byte: u8, encoding: Encoding) -> Option<char> {
    let text = encoding.decode(&[byte]);
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c != '\u{fffd}' && !c.is_control() => Some(c),
        _ => None,
    }
}

/// +2 for typographic punctuation, +1 for a letter next to an ASCII
/// letter (0 if it is a capital right after a lowercase letter), −5 for a
/// byte the encoding leaves undefined.
fn fit(decoded: Option<char>, before: Option<u8>, after: Option<u8>) -> i64 {
    let Some(c) = decoded else {
        return -5;
    };
    if matches!(c, '‘' | '’' | '“' | '”' | '–' | '—' | '…' | '•' | '«' | '»') {
        return 2;
    }
    if !c.is_alphabetic() {
        return 0;
    }
    let after_lowercase = before.is_some_and(|b| b.is_ascii_lowercase());
    if c.is_uppercase() && after_lowercase {
        return 0;
    }
    i64::from(
        after_lowercase
            || before.is_some_and(|b| b.is_ascii_alphabetic())
            || after.is_some_and(|b| b.is_ascii_alphabetic()),
    )
}

#[cfg(test)]
mod tests {
    use super::prefers_windows_1252;

    #[test]
    fn windows_accents_and_quotes_win() {
        let samples: [&[u8]; 2] = [b"caf\xe9 cr\xe8me", b"\x93quoted\x94 \x96 dash"];
        assert!(prefers_windows_1252(&samples));
    }

    #[test]
    fn mac_roman_accents_quotes_and_apostrophes_win() {
        let samples: [&[u8]; 3] = [b"caf\x8e cr\x8fme", b"\xd2quoted\xd3", b"student\xd5s"];
        assert!(!prefers_windows_1252(&samples));
    }

    #[test]
    fn ascii_is_a_tie() {
        assert!(!prefers_windows_1252(&[b"plain text"]));
    }
}
