//! What a spreadsheet prints: its print range, size, display options and heading sizes,
//! all stored in the spreadsheet `DSET` zone.
//!
//! Offsets from the `DSET` tag (generations 4 and 5; the 256 column widths sit at +76):
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 24 | 2 + 2 | document size: rows, columns (500 × 40 for a new sheet) |
//! | 32 | 4 × 2 | print range: top row, left column, bottom row, right column (0 = none) |
//! | 60 | 2 + 2 | default column width, default row height (points) |
//! | 364 | 1 each | display: cell grid, (solid lines), column headings, row headings |
//! | 380 (v4), 384 (v5) | 2 + 2 | column heading height, row heading width (points) |
//!
//! Sources: corpus experiments against AppleWorks 6's own prints of the 50 public
//! spreadsheets (`docs/format/tables.md`, "Print settings"): headings printed exactly where
//! the row-heading byte is 1 (27 of 50), the grid where the grid byte is 1, rows printed from
//! the print range's top row. libmwaw dumps these bytes undecoded.

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// Rows and columns of the print range, zero-based and inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellRange {
    /// First row.
    pub top: u16,
    /// First column.
    pub left: u16,
    /// Last row.
    pub bottom: u16,
    /// Last column.
    pub right: u16,
}

/// The print settings of a spreadsheet (generations 4–5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SheetPrint {
    /// Rows and columns of the document (Format > Document size).
    pub rows: u16,
    /// Columns of the document.
    pub columns: u16,
    /// The saved print range; `None` when none is set (a single cell is the cursor, not a
    /// range).
    pub range: Option<CellRange>,
    /// Draw the cell grid.
    pub grid: bool,
    /// Print the column letters above the cells.
    pub column_headings: bool,
    /// Print the row numbers left of the cells.
    pub row_headings: bool,
    /// Height of the column heading row in points (0 when not stored).
    pub heading_height: u16,
    /// Width of the row heading column in points (0 when not stored).
    pub heading_width: u16,
    /// Height of the rows the row-height list does not name (14 in most documents; the
    /// emulator prints follow it, e.g. 16-point rows in the public Checkbook Balancer).
    pub default_row_height: u16,
}

const SIZE_AT: usize = 24;
const RANGE_AT: usize = 32;
const FLAGS_AT: usize = 364;
const DEFAULT_ROW_AT: usize = 62;

/// The print settings of the spreadsheet zone at `tag` (ending at `zone_end`); `None` for
/// generations other than 4 and 5 or a zone too short to hold them.
#[must_use]
pub fn read_sheet_print(
    reader: &ByteReader,
    tag: usize,
    zone_end: usize,
    generation_byte: u8,
) -> Option<SheetPrint> {
    let headings_at = match generation_byte {
        4 => 380,
        5 => 384,
        _ => return None,
    };
    if tag + headings_at + 4 > zone_end {
        return None;
    }
    let word = |at: usize| reader.u16_at(tag + at);
    let flag = |at: usize| reader.u8_at(tag + FLAGS_AT + at).map(|b| b == 1);
    let range = CellRange {
        top: word(RANGE_AT)?,
        left: word(RANGE_AT + 2)?,
        bottom: word(RANGE_AT + 4)?,
        right: word(RANGE_AT + 6)?,
    };
    let is_range = range.bottom >= range.top
        && range.right >= range.left
        && (range.bottom > range.top || range.right > range.left);
    Some(SheetPrint {
        rows: word(SIZE_AT)?,
        columns: word(SIZE_AT + 2)?,
        range: is_range.then_some(range),
        grid: flag(0)?,
        column_headings: flag(2)?,
        row_headings: flag(3)?,
        heading_height: word(headings_at)?,
        heading_width: word(headings_at + 2)?,
        default_row_height: word(DEFAULT_ROW_AT)?,
    })
}
