//! Builds synthetic database parts (`docs/format/tables.md`): values,
//! the field directory and whole database documents.
// Fixtures are tiny, so length casts cannot truncate.
#![allow(dead_code, clippy::cast_possible_truncation)]

use super::header;
use super::table::{be16, be32, cell_content, extended, pascal, table_dset, StoredCell};

/// A database text value (generation 4–6 adds the size word).
pub fn db_text(generation: u8, text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if generation >= 4 {
        be16(&mut out, (2 + text.len()) as u16);
    }
    be16(&mut out, text.len() as u16);
    out.extend_from_slice(text);
    out
}

/// A database number value: flag word with the high bit, then 80 bits.
pub fn db_number(generation: u8, value: i64) -> Vec<u8> {
    let mut out = Vec::new();
    if generation >= 4 {
        be16(&mut out, 12);
    }
    be16(&mut out, 0x8000);
    out.extend_from_slice(&extended(value));
    out
}

/// The field directory: 12-byte header, then one record per field.
pub fn field_directory(record_size: u16, fields: &[(&[u8], u8)]) -> Vec<u8> {
    let mut out = Vec::new();
    be32(&mut out, 12 + u32::from(record_size) * fields.len() as u32);
    be16(&mut out, fields.len() as u16);
    be16(&mut out, 0xffff);
    be16(&mut out, 0);
    be16(&mut out, record_size);
    be16(&mut out, 0); // header size
    be16(&mut out, 1);
    for (name, kind) in fields {
        let start = out.len();
        out.extend_from_slice(&pascal(name));
        out.resize(start + 64, 0);
        out.push(*kind);
        out.resize(start + usize::from(record_size), 0);
    }
    out
}

/// A database document: header, table zone, field directory, two empty lists, cells.
pub fn database_document(generation: u8, fields: &[(&[u8], u8)], cells: &[StoredCell]) -> Vec<u8> {
    let record_size = if generation == 1 { 118 } else { 168 };
    let mut out = header(generation, 3, 512);
    out.extend_from_slice(&table_dset(3, 1));
    out.extend_from_slice(&field_directory(record_size, fields));
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&cell_content(cells));
    out
}
