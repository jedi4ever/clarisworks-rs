//! Mac Roman or Windows-1252? Both put ASCII in 0x00–0x7f; they differ
//! in where accented letters and typographic punctuation live (Mac Roman:
//! letters at 0x80–0x9f, quotes at 0xd2–0xd5; Windows-1252: quotes at
//! 0x91–0x94, letters at 0xc0–0xff). Each high byte is scored by how well
//! its character fits its neighbours in each encoding.

use crate::Encoding;

/// Windows-1252 needs positive evidence and must score strictly higher;
/// ties go to Mac Roman, the encoding of every corpus file (ClarisWorks
/// for Windows also stores Mac Roman text: `docs/format/text-encoding.md`).
/// A byte Windows-1252 leaves undefined (0x81, 0x8d, 0x8f, 0x90, 0x9d)
/// rules it out: real Windows text cannot hold one, while they are letters
/// in Mac Roman.
pub fn prefers_windows_1252(samples: &[&[u8]]) -> bool {
    let undefined = |b: &u8| *b >= 0x80 && decode_byte(*b, Encoding::Windows1252).is_none();
    if samples.iter().any(|sample| sample.iter().any(undefined)) {
        return false;
    }
    if !samples.iter().any(|sample| has_windows_evidence(sample)) {
        return false;
    }
    let (mut mac, mut windows) = (0i64, 0i64);
    for sample in samples {
        mac += score(sample, Encoding::MacRoman);
        windows += score(sample, Encoding::Windows1252);
    }
    windows > mac
}

/// A Windows-1252 lowercase accented letter (0xdf–0xff, where Mac Roman
/// keeps symbols and capitals) next to an ASCII letter, or a Windows
/// apostrophe (0x92) inside a word. Western Windows text nearly always
/// has one; in 1027 Mac Roman files with high bytes (private test set),
/// 10 that scored higher as Windows-1252 had none.
fn has_windows_evidence(sample: &[u8]) -> bool {
    sample.iter().enumerate().any(|(at, &byte)| {
        let before = at.checked_sub(1).and_then(|i| sample.get(i)).copied();
        let after = sample.get(at + 1).copied();
        match byte {
            0xdf..=0xff if byte != 0xf7 => is_letter(before) || is_letter(after),
            0x92 => is_letter(before) && is_letter(after),
            _ => false,
        }
    })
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

/// +2 for typographic punctuation where it fits its neighbours, −2 where
/// it does not (a Mac Roman letter read as Windows punctuation inside a
/// word: `Belgi‘`, `ge•nteresseerd`), +1 for a letter next to an ASCII
/// letter (0 if it is a capital right after a lowercase letter), −5 for a
/// byte the encoding leaves undefined, +1 for a no-break space.
fn fit(decoded: Option<char>, before: Option<u8>, after: Option<u8>) -> i64 {
    let Some(c) = decoded else {
        return -5;
    };
    if c == '\u{a0}' {
        // A no-break space (Mac Roman option-space) joins words or pads
        // runs of spaces; between digits and signs it is more likely a
        // Mac Roman † (0xa0) read as Windows-1252.
        let joins = |b: Option<u8>| b.is_some_and(|b| b.is_ascii_alphabetic() || b >= 0x80);
        return i64::from(joins(before) || joins(after));
    }
    if let Some(fits) = punctuation_fits(c, before, after) {
        return if fits { 2 } else { -2 };
    }
    if !c.is_alphabetic() {
        return 0;
    }
    let after_lowercase = before.is_some_and(|b| b.is_ascii_lowercase());
    if c.is_uppercase() && after_lowercase {
        return 0;
    }
    i64::from(after_lowercase || is_letter(before) || is_letter(after))
}

/// Whether a typographic mark sits where such marks go; `None` for any
/// other character. Corpus: in 245 Dutch Mac Roman files Windows-1252
/// read ë (0x91) as ‘ after a letter 1193 times, ï (0x95) as • between
/// letters 100 times (`docs/format/text-encoding.md`).
fn punctuation_fits(c: char, before: Option<u8>, after: Option<u8>) -> Option<bool> {
    let inside_word = is_letter(before) && is_letter(after);
    let after_space = before.is_none_or(|b| b.is_ascii_whitespace());
    let fits = match c {
        '‘' | '«' | '‹' | '„' | '‚' => !before.is_some_and(|b| b.is_ascii_alphanumeric()),
        '’' => !after_space,
        '”' | '»' | '›' => !after_space && !inside_word,
        '“' | '–' | '—' | '…' => !inside_word,
        '•' => after_space,
        _ => return None,
    };
    Some(fits)
}

fn is_letter(byte: Option<u8>) -> bool {
    byte.is_some_and(|b| b.is_ascii_alphabetic())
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
    fn mac_roman_dutch_letters_are_not_windows_punctuation() {
        // België, ideeën, geïnteresseerd, Müller, één: Mac Roman ë, ï, ü,
        // é read as Windows ‘ • Ÿ Ž.
        let samples: [&[u8]; 4] = [
            b"Belgi\x91 en idee\x91n",
            b"ge\x95nteresseerd",
            b"M\x9fller",
            b"\x8e\x8en keer",
        ];
        assert!(!prefers_windows_1252(&samples));
    }

    #[test]
    fn windows_bullets_and_dashes_in_place_still_win() {
        let samples: [&[u8]; 2] = [b"\x95 item\r\x95 caf\xe9", b"10 \x96 12, \x84so\x93"];
        assert!(prefers_windows_1252(&samples));
    }

    #[test]
    fn mac_roman_no_break_spaces_are_not_windows_capitals() {
        // Option-space (Mac Roman 0xca) is Windows Ê.
        let samples: [&[u8]; 2] = [b"Naam:\xcaJan\xcaen\xca\xcaPiet", b"\xcaop\xca"];
        assert!(!prefers_windows_1252(&samples));
    }

    #[test]
    fn mac_roman_daggers_are_not_windows_no_break_spaces() {
        // Mac Roman 0xa0 is †, Windows-1252 0xa0 a no-break space.
        let samples: [&[u8]; 2] = [b"(\xa01890) Jan \xa0 Piet", b"z\x9fster \xa0 1901"];
        assert!(!prefers_windows_1252(&samples));
    }

    #[test]
    fn a_byte_windows_leaves_undefined_rules_it_out() {
        // 0x8d (Mac Roman ç) has no Windows-1252 character.
        let samples: [&[u8]; 2] = [
            b"caf\xe9 cr\xe8me \x93quoted\x94 d\xe9j\xe0 \x93vu\x94 \x96 \x93ok\x94",
            b"gar\x8don",
        ];
        assert!(!prefers_windows_1252(&samples));
    }

    #[test]
    fn windows_needs_a_lowercase_letter_or_an_apostrophe() {
        // Mac Roman Ö (0x85) reads as Windows …, which fits before a word.
        let samples: [&[u8]; 2] = [b"\x85sterreich (\xa01901)", b"\x85rebro"];
        assert!(!prefers_windows_1252(&samples));
        assert!(prefers_windows_1252(&[b"\x85don\x92t"]));
    }

    #[test]
    fn windows_no_break_spaces_join_words_and_symbols_are_neutral() {
        // Windows-1252 0xa0 (no-break space) between words, 0xb0 (degree sign) after a
        // digit: neither speaks for an encoding, the accents decide.
        let samples: [&[u8]; 2] = [b"caf\xe9\xa0cr\xe8me", b"20\xb0 d\xe9j\xe0"];
        assert!(prefers_windows_1252(&samples));
    }

    #[test]
    fn ascii_is_a_tie() {
        assert!(!prefers_windows_1252(&[b"plain text"]));
    }
}
