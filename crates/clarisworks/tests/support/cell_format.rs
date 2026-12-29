//! Cell formats: the `CELL` list of the v4–6 style zone and styled spreadsheet files.
// Fixtures are tiny, so length casts cannot truncate.
#![allow(dead_code, clippy::cast_possible_truncation, clippy::cast_possible_wrap)]

use super::styles::{style_zone_and_end_table, tagged_list};
use super::table::{cell_content, table_dset, StoredCell};

/// One `CELL` record (18 bytes): three words, four bytes, then format code, digits,
/// alignment, borders, thousands, parentheses, wrap and lock bytes.
pub fn cell_format_record(code: u8, digits: u8, align: u8, thousands: bool, parentheses: bool) -> Vec<u8> {
    let mut out = vec![0xff, 0xff, 0, 0, 0, 0, 0, 0, 0, 0];
    out.extend_from_slice(&[
        code,
        digits,
        align,
        0,
        u8::from(thousands),
        u8::from(parentheses),
        0,
        0,
    ]);
    out
}

/// A style definition (28 bytes, v4–5 layout) naming a cell format.
pub fn style_with_cell_format(cell_format: i16) -> Vec<u8> {
    let mut out = vec![
        0xff, 0xff, 0, 0, 0, 1, 0xff, 0xff, 0, 0, 4, 10, 0, 1, 0xff, 0xff, 0, 0,
    ];
    for v in [0i16, cell_format, -1, -1, -1] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

/// A generation 4–6 cell with a style id: size, kind, format byte, style, value.
pub fn styled_cell_v5(kind: u8, style: i16, value: &[u8]) -> Vec<u8> {
    let mut out = ((4 + value.len()) as u16).to_be_bytes().to_vec();
    out.extend_from_slice(&[kind, 0]);
    out.extend_from_slice(&style.to_be_bytes());
    out.extend_from_slice(value);
    out
}

/// A v5 spreadsheet whose style zone maps style id *i* to `formats[i]` (one style each).
pub fn styled_spreadsheet(cells: &[StoredCell], formats: &[Vec<u8>]) -> Vec<u8> {
    let mut out = super::header(5, 2, 512);
    out.extend_from_slice(&table_dset(2, 1));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    let styles: Vec<Vec<u8>> = (0..formats.len())
        .map(|i| style_with_cell_format(i as i16))
        .collect();
    let lookup: Vec<Vec<u8>> = (0..formats.len())
        .map(|i| (i as i16).to_be_bytes().to_vec())
        .collect();
    let lists = vec![
        tagged_list(*b"CHAR", 20, &[&char_record(0, 0x1, 10, 10)]),
        tagged_list(*b"STYL", 28, &refs(&styles)),
        tagged_list(*b"CELL", 18, &refs(formats)),
        tagged_list(*b"LKUP", 2, &refs(&lookup)),
    ];
    let at = out.len();
    out.extend_from_slice(&style_zone_and_end_table(5, at, &lists));
    out
}

fn refs(list: &[Vec<u8>]) -> Vec<&[u8]> {
    list.iter().map(Vec::as_slice).collect()
}

/// One `CHAR` record (20 bytes): a word, six words, font id, face bits, size, colour index.
pub fn char_record(font: u16, face: u16, size: u8, color: u8) -> Vec<u8> {
    let mut out = vec![0xff, 0xff, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0];
    out.extend_from_slice(&font.to_be_bytes());
    out.extend_from_slice(&face.to_be_bytes());
    out.extend_from_slice(&[size, color]);
    out
}
