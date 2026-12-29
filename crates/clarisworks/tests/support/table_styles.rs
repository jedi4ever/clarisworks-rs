//! A styled spreadsheet: cells whose style leads to a `GRPH` fill (`docs/format/tables.md`).

use super::styles::{style_record, style_zone_and_end_table, tagged_list};
use super::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};

/// A style definition pointing at graphic style `graphic_id`.
pub fn styled(graphic_id: i16) -> Vec<u8> {
    let mut record = style_record(-1, -1);
    record[22..24].copy_from_slice(&graphic_id.to_be_bytes());
    record
}

pub fn graph_record(fill_color: u8, fill_pattern: i16) -> Vec<u8> {
    let mut out = vec![0u8; 28];
    out[13] = fill_color;
    out[14..16].copy_from_slice(&1i16.to_be_bytes());
    out[16..18].copy_from_slice(&fill_pattern.to_be_bytes());
    out
}

/// A1 "plain" (lookup 7, unknown), B1 "red" (lookup 1: palette colour 6, solid).
pub fn sheet_with_styles() -> Vec<u8> {
    // Cell styles are lookup ids: 7 is the builder's default, 1 a filled style.
    let mut filled = sheet_cell_v5(3, &pascal(b"red"));
    filled[4..6].copy_from_slice(&1i16.to_be_bytes());
    let cells = [
        stored(0, 0, sheet_cell_v5(3, &pascal(b"plain"))),
        stored(1, 0, filled),
    ];
    let mut bytes = spreadsheet_document(6, &cells);
    let at = bytes.len();
    let lists = vec![
        tagged_list(*b"STYL", 28, &[&styled(-1), &styled(1)]),
        tagged_list(*b"LKUP", 2, &[&[0, 0], &[0, 1]]),
        tagged_list(*b"GRPH", 28, &[&graph_record(0, 2), &graph_record(6, 2)]),
    ];
    bytes.extend_from_slice(&style_zone_and_end_table(6, at, &lists));
    bytes
}

/// Grows the spreadsheet `DSET` zone at 512 so it holds the 256 column widths at `at`
/// (76 in v5, 72 in v6), all 36 (72 pt) except column B (`b_width`).
pub fn with_column_widths(mut bytes: Vec<u8>, at: usize, b_width: u8) -> Vec<u8> {
    let zone = 512;
    let size = u32::from_be_bytes(bytes[zone + 4..zone + 8].try_into().unwrap()) as usize;
    let grown = at + 256 - 8;
    bytes.splice(zone + 8 + size..zone + 8 + size, vec![36u8; grown - size]);
    bytes[zone + 4..zone + 8].copy_from_slice(&(grown as u32).to_be_bytes());
    bytes[zone + at + 1] = b_width;
    bytes
}
