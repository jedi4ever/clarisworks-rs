//! One database value. Generations 4–6 put a size word first. Then a flag
//! word: the high bit means an 80-bit number follows; otherwise its low 12
//! bits are the text length and the top nibble says whether style runs follow.
//! Layout: `docs/format/tables.md#database-values`.

use crate::byte_reader::ByteReader;
use crate::table::cell_table::CellSlot;
use crate::table::extended::EXTENDED_LEN;
use crate::table::value::{extended_number, CellValue};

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
            if size.map_or(true, |size| (len + 2..=len + 4).contains(&size)) =>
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
