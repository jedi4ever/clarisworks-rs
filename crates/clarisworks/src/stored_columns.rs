//! The page and column boxes AppleWorks saved at the end of a text `DSET` zone: one record
//! per column of each page, with the first character it shows and how many lines it holds.
//! Layout: `docs/format/text-frames.md`, "Stored page columns".

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// One saved column box of a text frame, as AppleWorks laid the text out when saving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StoredColumn {
    /// Index of the first character shown in this column.
    pub first_char: u32,
    /// Box width in points.
    pub width: i16,
    /// Box height in points.
    pub height: i16,
    /// Number of text lines AppleWorks put in the column.
    pub line_count: i16,
    /// Height in points those lines use.
    pub used_height: i16,
    /// Position of the column in the frame's column list (0, 1, …).
    pub order: i16,
}

/// Record offsets, counted from the record start.
mod field {
    pub const WIDTH: usize = 4;
    pub const HEIGHT: usize = 6;
    pub const LINE_COUNT: usize = 12;
    pub const USED_HEIGHT: usize = 14;
    pub const ORDER: usize = 22;
}

/// Offset of the record count from the `DSET` tag.
const COUNT_OFFSET: usize = 8;
/// The fixed zone fields before the records (tag, size and the 30 header bytes).
const HEADER_END: usize = 38;

fn record_size(generation: Generation) -> Option<usize> {
    match generation {
        Generation::ClarisWorks4 | Generation::ClarisWorks5 | Generation::AppleWorks6 => Some(30),
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => None,
    }
}

/// Reads the column records of the zone at `offset` ending at `zone_end`. Empty when the
/// generation's record size is unknown, the records overlap the header, or their first
/// characters go back or pass `char_count`.
pub fn parse_stored_columns(
    reader: &ByteReader,
    offset: usize,
    zone_end: usize,
    generation: Generation,
    char_count: usize,
) -> Vec<StoredColumn> {
    read_columns(reader, offset, zone_end, generation, char_count).unwrap_or_default()
}

fn read_columns(
    reader: &ByteReader,
    offset: usize,
    zone_end: usize,
    generation: Generation,
    char_count: usize,
) -> Option<Vec<StoredColumn>> {
    let size = record_size(generation)?;
    let count = usize::from(reader.u16_at(offset.checked_add(COUNT_OFFSET)?)?);
    let first = zone_end.checked_sub(count.checked_mul(size)?)?;
    if first < offset.checked_add(HEADER_END)? {
        return None;
    }
    let mut columns = Vec::with_capacity(count);
    for index in 0..count {
        let at = first + index * size;
        let i16_at = |field: usize| reader.i16_at(at + field);
        let column = StoredColumn {
            first_char: reader.u32_at(at)?,
            width: i16_at(field::WIDTH)?,
            height: i16_at(field::HEIGHT)?,
            line_count: i16_at(field::LINE_COUNT)?,
            used_height: i16_at(field::USED_HEIGHT)?,
            order: i16_at(field::ORDER)?,
        };
        let previous = columns.last().map_or(0, |c: &StoredColumn| c.first_char);
        if column.first_char < previous || column.first_char as usize > char_count {
            return None;
        }
        columns.push(column);
    }
    Some(columns)
}
