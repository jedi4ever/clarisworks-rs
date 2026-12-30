//! Spreadsheet column widths (256 bytes in the table `DSET` zone) and the row-height list
//! after the cell table.
// Fixtures are tiny, so length casts cannot truncate.
#![allow(dead_code, clippy::cast_possible_truncation)]

use super::styles::record_list;
use super::table::{cell_content, StoredCell};

/// Where the width bytes start, counted from the `DSET` tag.
pub fn widths_offset(generation: u8) -> usize {
    if generation == 1 || generation >= 6 {
        72
    } else {
        76
    }
}

/// A spreadsheet `DSET` zone long enough to hold the 256 width bytes.
pub fn sheet_dset_with_widths(generation: u8, widths: &[u8; 256]) -> Vec<u8> {
    let at = widths_offset(generation);
    let mut body = vec![0u8; at - 8 + 256 + 16];
    body[12] = 2;
    body[14..16].copy_from_slice(&1u16.to_be_bytes());
    body[at - 8..at - 8 + 256].copy_from_slice(widths);
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// Print settings written into a spreadsheet zone (generations 4–5).
pub struct PrintBytes {
    pub size: (u16, u16),
    pub range: [u16; 4],
    pub flags: [u8; 4],
    pub headings: (u16, u16),
    pub default_row: u16,
}

/// A generation 4 or 5 spreadsheet zone (default widths) holding `print`.
pub fn sheet_dset_with_print(generation: u8, print: &PrintBytes) -> Vec<u8> {
    let mut zone = sheet_dset_with_widths(generation, &[36; 256]);
    zone.resize(8 + 76 + 256 + 64, 0);
    let len = (zone.len() - 8) as u32;
    zone[4..8].copy_from_slice(&len.to_be_bytes());
    let mut put = |at: usize, word: u16| zone[at..at + 2].copy_from_slice(&word.to_be_bytes());
    put(24, print.size.0);
    put(26, print.size.1);
    put(62, print.default_row);
    for (i, word) in print.range.iter().enumerate() {
        put(32 + 2 * i, *word);
    }
    let headings_at = if generation == 4 { 380 } else { 384 };
    put(headings_at, print.headings.0);
    put(headings_at + 2, print.headings.1);
    zone[364..368].copy_from_slice(&print.flags);
    zone
}

/// A spreadsheet document whose zone holds `print`.
pub fn sheet_with_print(generation: u8, print: &PrintBytes, cells: &[StoredCell]) -> Vec<u8> {
    let mut out = super::header(generation, 2, 512);
    out.extend_from_slice(&sheet_dset_with_print(generation, print));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    out.extend_from_slice(&[0; 32]);
    out
}

/// A spreadsheet with column widths and, after its cells, a row-height list.
pub fn sheet_with_geometry(
    generation: u8,
    widths: &[u8; 256],
    rows: &[(i16, i16)],
    cells: &[StoredCell],
) -> Vec<u8> {
    let mut out = super::header(generation, 2, 512);
    out.extend_from_slice(&sheet_dset_with_widths(generation, widths));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    let records: Vec<Vec<u8>> = rows
        .iter()
        .map(|(row, height)| [row.to_be_bytes(), height.to_be_bytes()].concat())
        .collect();
    let refs: Vec<&[u8]> = records.iter().map(Vec::as_slice).collect();
    out.extend_from_slice(&record_list(4, 0, &[], &refs));
    out.extend_from_slice(&[0; 32]);
    out
}

/// A spreadsheet with print settings, its cells, an empty row-height list, three empty lists
/// and the row page-break list.
pub fn sheet_with_breaks(print: &PrintBytes, cells: &[StoredCell], breaks: &[u16]) -> Vec<u8> {
    let mut out = super::header(5, 2, 512);
    out.extend_from_slice(&sheet_dset_with_print(5, print));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    out.extend_from_slice(&record_list(4, 0, &[], &[]));
    out.extend_from_slice(&[0; 12]);
    let records: Vec<[u8; 2]> = breaks.iter().map(|row| row.to_be_bytes()).collect();
    let refs: Vec<&[u8]> = records.iter().map(<[u8; 2]>::as_slice).collect();
    out.extend_from_slice(&record_list(2, 0, &[], &refs));
    out.extend_from_slice(&[0; 32]);
    out
}
