//! Builds synthetic spreadsheet and database zones (`docs/format/tables.md`):
//! a table `DSET`, the cell table (`CTAB` / `COLM` / `CHNK`) and the database
//! field directory.
// Fixtures are tiny, so length casts cannot truncate.
#![allow(dead_code, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use super::header;

pub fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
pub fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// One stored cell: column, row and the bytes the chunk holds for it.
pub struct StoredCell {
    pub column: u16,
    pub row: u16,
    pub bytes: Vec<u8>,
}

pub fn stored(column: u16, row: u16, bytes: Vec<u8>) -> StoredCell {
    StoredCell { column, row, bytes }
}

/// A `DSET` zone of the given kind (2 spreadsheet, 3 database), 30 bytes long.
pub fn table_dset(kind: u8, zone_id: u16) -> Vec<u8> {
    let mut body = vec![0u8; 30];
    body[12] = kind;
    body[14..16].copy_from_slice(&zone_id.to_be_bytes());
    let mut out = b"DSET".to_vec();
    be32(&mut out, body.len() as u32);
    out.extend_from_slice(&body);
    out
}

/// The cell table: outer length, `CTAB` root, then a `COLM` and `CHNK`s per column.
pub fn cell_content(cells: &[StoredCell]) -> Vec<u8> {
    let max_column = cells.iter().map(|c| c.column).max().unwrap_or(0);
    let max_row = cells.iter().map(|c| c.row).max().unwrap_or(0);
    let mut root = b"CTAB".to_vec();
    be16(&mut root, max_column);
    be16(&mut root, max_row);
    let mut columns = Vec::new();
    for column in 0..256u16 {
        let in_column: Vec<&StoredCell> = cells.iter().filter(|c| c.column == column).collect();
        be32(
            &mut root,
            if in_column.is_empty() {
                0
            } else {
                0x1000 + u32::from(column)
            },
        );
        if !in_column.is_empty() {
            columns.extend_from_slice(&column_zone(&in_column));
        }
    }
    let mut out = Vec::new();
    be32(&mut out, 0); // patched below: length including this word
    be16(&mut out, 1);
    be32(&mut out, root.len() as u32);
    out.extend_from_slice(&root);
    out.extend_from_slice(&columns);
    let len = out.len() as u32;
    out[0..4].copy_from_slice(&len.to_be_bytes());
    out
}

fn column_zone(cells: &[&StoredCell]) -> Vec<u8> {
    let first = cells.iter().map(|c| c.row / 64).min().unwrap_or(0);
    let last = cells.iter().map(|c| c.row / 64).max().unwrap_or(0);
    let mut colm = b"COLM".to_vec();
    be16(&mut colm, first);
    be16(&mut colm, last);
    let mut chunks = Vec::new();
    for group in first..=last {
        let in_group: Vec<&&StoredCell> = cells.iter().filter(|c| c.row / 64 == group).collect();
        be32(
            &mut colm,
            if in_group.is_empty() {
                0
            } else {
                0x2000 + u32::from(group)
            },
        );
        if !in_group.is_empty() {
            chunks.extend_from_slice(&chunk(&in_group));
        }
    }
    let mut out = Vec::new();
    be32(&mut out, colm.len() as u32);
    out.extend_from_slice(&colm);
    out.extend_from_slice(&chunks);
    out
}

fn chunk(cells: &[&&StoredCell]) -> Vec<u8> {
    let mut offsets = [0u16; 64];
    let mut payload = Vec::new();
    for cell in cells {
        offsets[usize::from(cell.row % 64)] = 140 + payload.len() as u16;
        payload.extend_from_slice(&cell.bytes);
        if payload.len() % 2 == 1 {
            payload.push(0);
        }
    }
    let capacity = payload.len().div_ceil(0x100).max(1) * 0x100;
    payload.resize(capacity, 0);
    let mut body = b"CHNK".to_vec();
    be16(&mut body, cells.len() as u16);
    be16(&mut body, capacity as u16);
    be32(&mut body, 0); // two opaque words
    for offset in offsets {
        be16(&mut body, offset);
    }
    body.extend_from_slice(&payload);
    let mut out = Vec::new();
    be32(&mut out, body.len() as u32);
    out.extend_from_slice(&body);
    out
}

/// An 80-bit extended number for an integer value.
pub fn extended(value: i64) -> [u8; 10] {
    let mut out = [0u8; 10];
    if value == 0 {
        return out;
    }
    let magnitude = value.unsigned_abs();
    let shift = magnitude.leading_zeros();
    let exponent = 16383 + 63 - shift as u16;
    out[0..2].copy_from_slice(&exponent.to_be_bytes());
    if value < 0 {
        out[0] |= 0x80;
    }
    out[2..10].copy_from_slice(&(magnitude << shift).to_be_bytes());
    out
}

/// A generation 4–6 spreadsheet cell: size, kind, format, style, value bytes.
pub fn sheet_cell_v5(kind: u8, value: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    be16(&mut out, (4 + value.len()) as u16);
    out.extend_from_slice(&[kind, 0, 0, 7]);
    out.extend_from_slice(value);
    out
}

pub fn pascal(text: &[u8]) -> Vec<u8> {
    let mut out = vec![text.len() as u8];
    out.extend_from_slice(text);
    out
}

/// A generation 4–6 formula cell with its cached value of kind `result`.
pub fn formula_cell_v5(tokens: &[u8], result: u8, cached: &[u8]) -> Vec<u8> {
    let mut value = vec![result, 0, tokens.len() as u8];
    value.extend_from_slice(tokens);
    value.push(0);
    value.extend_from_slice(cached);
    sheet_cell_v5(4, &value)
}

/// A generation 1–3 spreadsheet cell: kind nibble + format nibble, flags, value.
pub fn sheet_cell_v1(kind: u8, value: &[u8]) -> Vec<u8> {
    let mut out = vec![kind << 4, 0];
    out.extend_from_slice(value);
    out
}

/// A generation 1–3 formula cell: token size, tokens, even padding, result header, value.
pub fn formula_cell_v1(tokens: &[u8], result: u8, cached: &[u8]) -> Vec<u8> {
    let mut value = vec![tokens.len() as u8];
    value.extend_from_slice(tokens);
    if value.len() % 2 == 1 {
        value.push(0);
    }
    value.extend_from_slice(&[result << 4, 0]);
    value.extend_from_slice(cached);
    sheet_cell_v1(4, &value)
}

/// A spreadsheet document: header, the table zone, two empty lists, the cells.
pub fn spreadsheet_document(generation: u8, cells: &[StoredCell]) -> Vec<u8> {
    let mut out = header(generation, 2, 512);
    out.extend_from_slice(&table_dset(2, 1));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    out
}
