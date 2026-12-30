//! AppleWorks 6 tables (Table > Insert Table…): a `DSET` zone of kind 6 that a graphics zone
//! places like any frame, followed by its lists: borders (18-byte records), cells (32-byte
//! records), two integer lists, cell pointers and per-cell border ids. Each cell names the
//! text zone that holds its text. Facts: libmwaw `ClarisWksTable::readTableZone`,
//! `readTableBorders`, `readTableCells` (field positions), checked on synthetic documents
//! made in AppleWorks 6 (`tools/emulator/guest/make-tables.applescript`): 2×3, 3×2, 1×1 and
//! 5×5 tables give that many cells, borders at the cell edges and the typed text in the zone
//! of cell A1. Layout: `docs/format/aw6-tables.md`. No public or private file has one.

use crate::byte_reader::ByteReader;
use crate::style::read_record_list;
use serde::Serialize;

/// One AppleWorks 6 table.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Aw6Table {
    /// The table's `DSET` zone id (a graphics zone places it as a `Table` zone object).
    pub zone_id: u16,
    /// Width and height in points.
    pub size: (f32, f32),
    /// The cells, in stored order (row by row in the samples).
    pub cells: Vec<Aw6Cell>,
    /// The border segments.
    pub borders: Vec<Aw6Border>,
}

/// One cell: its box in points from the table's top-left corner, its text zone and style.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Aw6Cell {
    /// Top, left, bottom, right.
    pub bounds: [f32; 4],
    /// The text zone of the cell's text; `None` for a cell never typed in.
    pub text_zone: Option<u16>,
    /// Style lookup id (graphic style: fill; `KSEN`: alignment, diagonals).
    pub style: Option<i16>,
}

/// One border segment between two points (x, y) of the table.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Aw6Border {
    /// Start point (x, y).
    pub from: (f32, f32),
    /// End point (x, y).
    pub to: (f32, f32),
    /// Style lookup id (graphic style: line width and colour; `KSEN`: line kind).
    pub style: Option<i16>,
}

const TABLE_KIND: u8 = 6;
const BORDER_RECORD: usize = 18;
const CELL_RECORD: usize = 32;

/// Every table zone of the file.
#[must_use]
pub fn find_aw6_tables(reader: &ByteReader) -> Vec<Aw6Table> {
    reader
        .find_tags(*b"DSET")
        .filter_map(|at| parse_table(reader, at))
        .collect()
}

fn fixed(reader: &ByteReader, at: usize) -> Option<f32> {
    let raw = i32::from_be_bytes(reader.slice(at, 4)?.try_into().ok()?);
    // 24.8 fixed point; table coordinates stay far below f32's exact range.
    #[allow(clippy::cast_precision_loss)]
    Some(raw as f32 / 256.0)
}

fn style_of(raw: u16) -> Option<i16> {
    i16::try_from(raw).ok()
}

fn parse_table(reader: &ByteReader, at: usize) -> Option<Aw6Table> {
    if reader.u8_at(at + 20)? != TABLE_KIND {
        return None;
    }
    let zone_id = reader.u16_at(at + 22)?;
    let size = (fixed(reader, at + 24)?, fixed(reader, at + 28)?);
    if !(size.0 > 0.0 && size.1 > 0.0) {
        return None;
    }
    let borders_at = at.checked_add(8)?.checked_add(reader.u32_at(at + 4)? as usize)?;
    let borders = read_record_list(reader, borders_at, false)?;
    let cells_at = borders_at + 4 + reader.u32_at(borders_at)? as usize;
    let cells = read_record_list(reader, cells_at, false)?;
    let border_ok = borders.records.iter().all(|r| r.len() >= BORDER_RECORD);
    let cell_ok = cells.records.iter().all(|r| r.len() >= CELL_RECORD);
    if !border_ok || !cell_ok {
        return None;
    }
    Some(Aw6Table {
        zone_id,
        size,
        cells: cells
            .records
            .iter()
            .map(|r| parse_cell(r))
            .collect::<Option<_>>()?,
        borders: borders
            .records
            .iter()
            .map(|r| parse_border(r))
            .collect::<Option<_>>()?,
    })
}

fn parse_cell(record: &[u8]) -> Option<Aw6Cell> {
    let r = ByteReader::new(record);
    let zone = r.u32_at(24)?;
    Some(Aw6Cell {
        bounds: [fixed(&r, 0)?, fixed(&r, 4)?, fixed(&r, 8)?, fixed(&r, 12)?],
        text_zone: u16::try_from(zone).ok().filter(|z| *z != 0),
        style: style_of(r.u16_at(30)?),
    })
}

fn parse_border(record: &[u8]) -> Option<Aw6Border> {
    let r = ByteReader::new(record);
    Some(Aw6Border {
        from: (fixed(&r, 4)?, fixed(&r, 0)?),
        to: (fixed(&r, 12)?, fixed(&r, 8)?),
        style: style_of(r.u16_at(16)?),
    })
}

#[cfg(test)]
#[path = "aw6_table_test.rs"]
mod tests;
