//! Shift-JIS or a single-byte encoding? Japanese text decodes without
//! error to kana and kanji with many high trail bytes; Mac Roman accents
//! rarely do (`docs/format/text-encoding.md`).

/// Every sample decodes without error, at least two thirds of the
/// non-ASCII characters are kana, kanji or full-width forms, and at least
/// two (and a quarter) of the double-byte pairs have a high trail byte.
/// Mac Roman text fails this: an accented letter followed by a space is
/// an invalid pair, one followed by an ASCII letter makes a pair with a
/// low trail byte ("Cat\x8egorie"), and its quotes and symbols
/// (0xa1–0xdf) decode to half-width katakana, which do not count.
pub fn looks_like_shift_jis(samples: &[&[u8]]) -> bool {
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
        // A half-width katakana among them counts against, but not enough.
        let with_kana: &[u8] = b"\x81\x73\x8e\xd0\x96\xbc\x81\x74 \xb1";
        assert!(looks_like_shift_jis(&[with_kana]));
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
}
