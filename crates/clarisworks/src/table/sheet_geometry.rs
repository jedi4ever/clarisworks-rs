//! Spreadsheet column widths and row heights.
//!
//! - Widths: 256 bytes in the spreadsheet `DSET` zone, from tag +76 (generations 2–5) or +72
//!   (1 and 6), one per column, in units of 2 points (36 = one inch, the default).
//! - Heights: a record list right after the cell table, 4-byte records: row (i16) and
//!   height in points (i16; 0 hides the row); rows not listed are 14 points high.
//!
//! Sources: libmwaw `ClarisWksSpreadsheet::readSpreadsheetZone` (the width offsets; it sends
//! twice the byte as the width in points) and `readRowHeightZone` (the list, the 14-point
//! default); corpus: widths in all 65 public spreadsheet documents, height lists in 53.

use crate::byte_reader::ByteReader;
use crate::style::read_record_list;

/// Columns a spreadsheet has.
const COLUMNS: usize = 256;
/// Points per stored width unit.
const WIDTH_UNIT: u16 = 2;
/// Default column width and row height in points (libmwaw).
pub const DEFAULT_COLUMN_WIDTH: f32 = 72.0;
pub const DEFAULT_ROW_HEIGHT: f32 = 14.0;

/// The widths in points; empty when the zone (`tag`..`zone_end`) is too short to hold them.
pub fn read_column_widths(reader: &ByteReader, tag: usize, zone_end: usize, generation_byte: u8) -> Vec<u16> {
    let at = tag
        + if generation_byte == 1 || generation_byte >= 6 {
            72
        } else {
            76
        };
    if at + COLUMNS > zone_end {
        return Vec::new();
    }
    reader
        .slice(at, COLUMNS)
        .map(|bytes| bytes.iter().map(|w| u16::from(*w) * WIDTH_UNIT).collect())
        .unwrap_or_default()
}

/// The row-height list at `at` (the end of the cell table): (row, height) pairs; empty when
/// no list of 4-byte records with plausible values starts there.
pub fn read_row_heights(reader: &ByteReader, at: usize) -> Vec<(u32, u16)> {
    let Some(list) = read_record_list(reader, at, true) else {
        return Vec::new();
    };
    list.records
        .iter()
        .map(|record| {
            let row = i16::from_be_bytes([*record.first()?, *record.get(1)?]);
            let height = i16::from_be_bytes([*record.get(2)?, *record.get(3)?]);
            let valid = record.len() == 4 && row >= 0 && height >= 0;
            valid.then(|| (u32::from(row.unsigned_abs()), height.unsigned_abs()))
        })
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

/// Lists between the row-height list and the row page breaks (generations 4–5).
const LISTS_BEFORE_BREAKS: usize = 3;

/// The rows a page break comes before (Insert Page Break), from the list zone that follows
/// the row-height list at `at` and three more lists: 2-byte records, rising row numbers.
/// Empty when there are none or the lists do not validate. Corpus: the public Home
/// Inventory, Weekly Planner and Income Statement stationery, whose AppleWorks prints start
/// a page at exactly these rows.
pub fn read_row_breaks(reader: &ByteReader, at: usize) -> Vec<u16> {
    let mut pos = at;
    for _ in 0..=LISTS_BEFORE_BREAKS {
        let Some(size) = reader.u32_at(pos) else {
            return Vec::new();
        };
        let Some(next) = pos.checked_add(4).and_then(|p| p.checked_add(size as usize)) else {
            return Vec::new();
        };
        pos = next;
    }
    let Some(list) = read_record_list(reader, pos, true) else {
        return Vec::new();
    };
    let rows: Option<Vec<u16>> = list
        .records
        .iter()
        .map(|record| (record.len() == 2).then(|| u16::from_be_bytes([record[0], record[1]])))
        .collect();
    rows.filter(|rows| rows.windows(2).all(|pair| pair[0] < pair[1]))
        .unwrap_or_default()
}
