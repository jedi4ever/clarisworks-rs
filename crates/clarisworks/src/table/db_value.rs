//! One database value. Generations 4–6 put a size word first. Then a flag
//! word: the high bit means an 80-bit number follows; otherwise its low 12
//! bits are the text length and the top nibble says whether style runs follow.
//! Layout: `docs/format/tables.md#database-values`.

use crate::byte_reader::ByteReader;
use crate::char_run::{entry_size, parse_runs, CharRun};
use crate::table::cell_table::CellSlot;
use crate::table::extended::EXTENDED_LEN;
use crate::table::value::{extended_number, CellValue};
use crate::Generation;

const NUMBER_FLAG: u16 = 0x8000;
const LENGTH_MASK: u16 = 0x0fff;
const PLAIN_TEXT: u16 = 0;
const STYLED_TEXT: u16 = 2;
/// Seen in generation 1 files only (corpus: 2 values, e.g. `Sales Report`); plain text.
const FLAGGED_TEXT: u16 = 4;

/// Decodes the value in `slot`; `None` when its size word does not fit.
pub fn parse_db_value(reader: &ByteReader, slot: &CellSlot, generation_byte: u8) -> Option<CellValue> {
    let room = reader.slice(slot.offset, slot.limit.checked_sub(slot.offset)?)?;
    let sized = generation_byte >= 4;
    let (value, size) = if sized {
        let size = usize::from(u16::from_be_bytes([*room.first()?, *room.get(1)?]));
        (room.get(2..2 + size)?, Some(size))
    } else {
        (room, None)
    };
    let word = u16::from_be_bytes([*value.first()?, *value.get(1)?]);
    let body = &value[2..];
    if word & NUMBER_FLAG != 0 {
        if size.is_some_and(|size| size != 2 + EXTENDED_LEN) {
            return Some(unknown(word, value));
        }
        return Some(extended_number(body).unwrap_or_else(|| unknown(word, value)));
    }
    let len = usize::from(word & LENGTH_MASK);
    let text = body.get(..len);
    let decoded = match (word >> 12, text) {
        // The size covers the text plus at most two padding bytes.
        (PLAIN_TEXT | FLAGGED_TEXT, Some(text))
            if size.is_none_or(|size| (len + 2..=len + 4).contains(&size)) =>
        {
            Some(CellValue::Text(text.to_vec()))
        }
        (STYLED_TEXT, Some(text)) => Some(CellValue::Text(text.to_vec())),
        _ => None,
    };
    Some(decoded.unwrap_or_else(|| unknown(word, value)))
}

fn unknown(word: u16, value: &[u8]) -> CellValue {
    CellValue::Unknown {
        kind: u8::try_from(word >> 12).unwrap_or(0),
        raw: value.to_vec(),
    }
}

/// Whether the value in `slot` is text stored with its own style runs (flag word's top
/// nibble 2). AppleWorks prints a generation 2–3 database holding such values in its
/// default style (`docs/format/database.md`, "Field fonts").
#[must_use]
pub fn has_style_runs(reader: &ByteReader, slot: &CellSlot, generation_byte: u8) -> bool {
    let at = if generation_byte >= 4 {
        slot.offset + 2
    } else {
        slot.offset
    };
    at + 2 <= slot.limit
        && reader
            .u16_at(at)
            .is_some_and(|word| word & NUMBER_FLAG == 0 && word >> 12 == STYLED_TEXT)
}

/// The style runs a generation 4–6 database stores after a styled text value: the text,
/// a pad byte to an even length, a run count, then the runs as in a text zone (public
/// `Making a Presentation`: one or two 12-byte runs; AppleWorks prints the value at the
/// runs' size, `docs/format/database.md`). `None` for other values, older generations, or
/// runs that do not fill the value's size exactly.
#[must_use]
pub fn value_style_runs(reader: &ByteReader, slot: &CellSlot, generation_byte: u8) -> Option<Vec<CharRun>> {
    let generation = match generation_byte {
        4 => Generation::ClarisWorks4,
        5 => Generation::ClarisWorks5,
        6.. => Generation::AppleWorks6,
        _ => return None,
    };
    let size = usize::from(reader.u16_at(slot.offset)?);
    let value = reader.slice(slot.offset + 2, size)?;
    if slot.offset + 2 + size > slot.limit {
        return None;
    }
    let word = u16::from_be_bytes([*value.first()?, *value.get(1)?]);
    if word & NUMBER_FLAG != 0 || word >> 12 != STYLED_TEXT {
        return None;
    }
    let len = usize::from(word & LENGTH_MASK);
    let after = 2 + len + len % 2;
    let count = usize::from(u16::from_be_bytes([*value.get(after)?, *value.get(after + 1)?]));
    let body = value.get(after + 2..)?;
    if count == 0 || body.len() != count * entry_size(generation) {
        return None;
    }
    parse_runs(body, generation)
}

#[cfg(test)]
mod tests {
    use super::{has_style_runs, parse_db_value, value_style_runs, ByteReader, CellSlot, CellValue};

    fn value(bytes: &[u8], generation: u8) -> Option<CellValue> {
        let slot = CellSlot {
            column: 0,
            row: 0,
            offset: 0,
            limit: bytes.len(),
        };
        parse_db_value(&ByteReader::new(bytes), &slot, generation)
    }

    #[test]
    fn styled_text_is_text_and_other_kinds_keep_their_bytes() {
        // Size 5, styled text (kind 2) of length 3.
        assert_eq!(
            value(b"\0\x05\x20\x03abc", 5),
            Some(CellValue::Text(b"abc".to_vec()))
        );
        // Kind 3 is not a known value kind.
        assert_eq!(
            value(b"\0\x05\x30\x03abc", 5),
            Some(CellValue::Unknown {
                kind: 3,
                raw: b"\x30\x03abc".to_vec()
            })
        );
        // A plain text whose size word leaves more than two padding bytes.
        let padded = value(b"\0\x08\0\x01a\0\0\0\0\0", 5);
        assert!(
            matches!(padded, Some(CellValue::Unknown { kind: 0, .. })),
            "{padded:?}"
        );
    }

    #[test]
    fn tells_text_stored_with_its_own_style_runs() {
        let slot = |bytes: &[u8]| CellSlot {
            column: 0,
            row: 0,
            offset: 0,
            limit: bytes.len(),
        };
        let styled = b"\x20\x03abc\0\0\0\0\0\x0e\0\0\x0a\x01";
        assert!(has_style_runs(&ByteReader::new(styled), &slot(styled), 2));
        assert!(!has_style_runs(
            &ByteReader::new(b"\0\x03abc"),
            &slot(b"\0\x03abc"),
            2
        ));
        let sized = b"\0\x05\x20\x03abc";
        assert!(has_style_runs(&ByteReader::new(sized), &slot(sized), 5));
        let number = b"\x80\0\x40\x00";
        assert!(!has_style_runs(&ByteReader::new(number), &slot(number), 2));
    }

    #[test]
    fn reads_the_runs_after_a_styled_value_of_generation_4_to_6() {
        let slot = |bytes: &[u8]| CellSlot {
            column: 0,
            row: 0,
            offset: 0,
            limit: bytes.len(),
        };
        // `Making a Presentation`: text of 3, a pad byte, one run (font 20, bold, 16 pt).
        let value = b"\0\x14\x20\x03abc\xe0\0\x01\0\0\0\0\0\x14\0\x01\x10\x01\0\x08";
        let runs = value_style_runs(&ByteReader::new(value), &slot(value), 5).expect("runs");
        assert_eq!(runs.len(), 1);
        assert_eq!((runs[0].font_id, runs[0].face.0, runs[0].size), (20, 1, 16));
        assert!(value_style_runs(&ByteReader::new(value), &slot(value), 2).is_none());
        // A count that does not fill the value.
        let short = b"\0\x14\x20\x03abc\xe0\0\x02\0\0\0\0\0\x14\0\x01\x10\x01\0\x08";
        assert!(value_style_runs(&ByteReader::new(short), &slot(short), 5).is_none());
    }

    #[test]
    fn a_number_of_the_wrong_size_is_unknown() {
        let bytes = b"\0\x04\x80\0\x40\x00";
        assert!(matches!(
            value(bytes, 5),
            Some(CellValue::Unknown { kind: 8, .. })
        ));
        // Generations 1-3 have no size word: the flag word comes first.
        assert_eq!(value(b"\0\x02hi", 2), Some(CellValue::Text(b"hi".to_vec())));
        assert_eq!(value(b"\0", 5), None);
    }
}
