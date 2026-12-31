//! The number the first page prints: Format > Document, "Start at page" (ADR 0074).
//!
//! A big-endian u16 in the fixed header area: offset 96 in generation 5 files, 100 in
//! AppleWorks 6. Found by corpus experiment against AppleWorks's prints: 272 of the 273
//! public generation 5 files hold 1 and the one that holds 0, the `Business Plan` stationery,
//! prints `Page 0` on its first page and counts on from there; all 55 public AppleWorks 6 files
//! hold 1; of the private AppleWorks 6 prints whose value is not 1, 155 pages print
//! start + page − 1 where ours printed the page index, 61 the index (`docs/format/page-setup.md`).
//! Other generations: not known (1).

use crate::byte_reader::ByteReader;
use crate::Generation;

/// Largest start number taken as stored (the dialog allows four digits).
const MAX_START: u16 = 9999;

/// The first page's number; `None` when the generation's word is not known or out of range.
pub(super) fn first_page_number(reader: &ByteReader, generation: Generation) -> Option<u16> {
    let at = match generation {
        Generation::ClarisWorks5 => 96,
        Generation::AppleWorks6 => 100,
        _ => return None,
    };
    reader.u16_at(at).filter(|n| *n <= MAX_START)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(at: usize, value: u16) -> Vec<u8> {
        let mut bytes = vec![0; 120];
        bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
        bytes
    }

    #[test]
    fn generation_five_and_six_store_the_start() {
        let five = header(96, 0);
        assert_eq!(
            first_page_number(&ByteReader::new(&five), Generation::ClarisWorks5),
            Some(0)
        );
        let six = header(100, 117);
        assert_eq!(
            first_page_number(&ByteReader::new(&six), Generation::AppleWorks6),
            Some(117)
        );
    }

    #[test]
    fn other_generations_and_wild_values_are_unknown() {
        let bytes = header(96, 3);
        assert_eq!(
            first_page_number(&ByteReader::new(&bytes), Generation::ClarisWorks4),
            None
        );
        let wild = header(100, 40_000);
        assert_eq!(
            first_page_number(&ByteReader::new(&wild), Generation::AppleWorks6),
            None
        );
    }
}
