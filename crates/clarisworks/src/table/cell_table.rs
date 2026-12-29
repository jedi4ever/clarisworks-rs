//! The cell table shared by spreadsheets and databases: a `CTAB` root with
//! one marker per column, a `COLM` per present column with one marker per
//! 64-row group, and a `CHNK` per present group holding up to 64 cells.
//! Layout: `docs/format/tables.md`.

use crate::byte_reader::ByteReader;

/// Where one stored cell's bytes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSlot {
    pub column: u32,
    pub row: u32,
    /// File offset of the cell's first byte.
    pub offset: usize,
    /// End of the room the chunk gives this cell (next cell or chunk end).
    pub limit: usize,
}

/// A validated cell table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellTable {
    /// File offset of the outer length word.
    pub offset: usize,
    /// File offset just past the table (the outer length counts from `offset`).
    pub end: usize,
    /// Largest column and row index the root declares.
    pub max_column: u16,
    pub max_row: u16,
    /// Cells in file order (column by column, rows ascending).
    pub slots: Vec<CellSlot>,
}

const CTAB_LEN: u32 = 0x408;
const COLUMN_MARKERS: usize = 256;
const ROWS_PER_GROUP: u32 = 64;
const CHUNK_HEADER: usize = 140;
const CHUNK_OFFSETS: usize = 12;
/// Most cells read from one table; the counts in the file are untrusted.
pub const MAX_CELLS: usize = 1 << 20;

/// Reads the cell table whose `CTAB` tag is at `tag`.
pub fn parse_cell_table(reader: &ByteReader, tag: usize) -> Option<CellTable> {
    let offset = tag.checked_sub(10)?;
    if reader.slice(tag, 4)? != b"CTAB" || reader.u32_at(tag - 4)? != CTAB_LEN {
        return None;
    }
    let end = offset.checked_add(reader.u32_at(offset)? as usize)?;
    let root_end = tag + CTAB_LEN as usize;
    if end < root_end || reader.slice(offset, end - offset).is_none() {
        return None;
    }
    let max_column = u16::try_from(i16_at(reader, tag + 4)?)
        .ok()
        .filter(|c| usize::from(*c) < COLUMN_MARKERS)?;
    let max_row = u16::try_from(i16_at(reader, tag + 6)?).ok()?;
    let mut table = CellTable {
        offset,
        end,
        max_column,
        max_row,
        slots: Vec::new(),
    };
    let mut next = root_end;
    for column in 0..=u32::from(max_column) {
        if reader.u32_at(tag + 8 + 4 * column as usize)? == 0 {
            continue;
        }
        // A column that does not validate ends the walk; earlier columns stay.
        match read_column(reader, next, (end, max_row), column, &mut table.slots) {
            Some(after) => next = after,
            None => break,
        }
    }
    Some(table)
}

/// Reads a `COLM` and its chunks at `at`; returns the offset after them.
/// The length may exceed the group markers (corpus: one zone with 16 more
/// bytes); the chunks start after the length, and each must validate.
/// `bounds` is the table end and the largest row the root declares.
fn read_column(
    reader: &ByteReader,
    at: usize,
    bounds: (usize, u16),
    column: u32,
    slots: &mut Vec<CellSlot>,
) -> Option<usize> {
    let end = bounds.0;
    let len = reader.u32_at(at)? as usize;
    let first = u32::try_from(i16_at(reader, at + 8)?).ok()?;
    let last = u32::try_from(i16_at(reader, at + 10)?).ok()?;
    let groups = last.checked_sub(first)? as usize + 1;
    if reader.slice(at + 4, 4)? != b"COLM" || len < 8 + 4 * groups || at + 4 + len > end {
        return None;
    }
    let mut column_slots = Vec::new();
    let mut next = at + 4 + len;
    for (group, row_group) in (0..groups).zip(first..) {
        if slots.len() + column_slots.len() >= MAX_CELLS {
            break;
        }
        if reader.u32_at(at + 12 + 4 * group)? != 0 {
            let first_row = row_group * ROWS_PER_GROUP;
            next = read_chunk(reader, next, bounds, column, first_row, &mut column_slots)?;
        }
    }
    slots.append(&mut column_slots);
    Some(next)
}

/// Reads one `CHNK` at `at`; returns the offset after it.
fn read_chunk(
    reader: &ByteReader,
    at: usize,
    (end, max_row): (usize, u16),
    column: u32,
    first_row: u32,
    slots: &mut Vec<CellSlot>,
) -> Option<usize> {
    let len = reader.u32_at(at)? as usize;
    let body = at + 4;
    let count = usize::from(reader.u16_at(body + 4)?);
    let capacity = usize::from(reader.u16_at(body + 6)?);
    if reader.slice(body, 4)? != b"CHNK" || len != CHUNK_HEADER + capacity || body + len > end {
        return None;
    }
    let mut cells: Vec<(usize, u32)> = Vec::with_capacity(count);
    for index in 0..ROWS_PER_GROUP {
        let relative = usize::from(reader.u16_at(body + CHUNK_OFFSETS + 2 * index as usize)?);
        if relative != 0 {
            if !(CHUNK_HEADER..len).contains(&relative) || first_row + index > u32::from(max_row) {
                return None;
            }
            cells.push((relative, first_row + index));
        }
    }
    if cells.len() != count {
        return None;
    }
    let mut starts: Vec<usize> = cells.iter().map(|(relative, _)| *relative).collect();
    starts.sort_unstable();
    if starts.windows(2).any(|pair| pair[0] == pair[1]) {
        return None;
    }
    for (relative, row) in cells {
        let next_start = starts.iter().copied().find(|s| *s > relative).unwrap_or(len);
        slots.push(CellSlot {
            column,
            row,
            offset: body + relative,
            limit: body + next_start,
        });
    }
    Some(body + len)
}

pub fn i16_at(reader: &ByteReader, offset: usize) -> Option<i16> {
    let b = reader.slice(offset, 2)?;
    Some(i16::from_be_bytes([b[0], b[1]]))
}
