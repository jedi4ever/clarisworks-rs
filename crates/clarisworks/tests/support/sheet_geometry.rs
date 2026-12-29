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
