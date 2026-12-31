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

/// One style run of a styled database value: first character, font number, face bits, size.
pub struct ValueRun {
    pub start: u32,
    pub font: u16,
    pub face: u16,
    pub size: u8,
}

/// A generation 4–6 styled text value (flag word kind 2): size word, flag word, the text, a
/// pad byte to an even length, the run count, then `count` runs of the text zone's size (12
/// bytes in generations 4–5, 18 in 6) of which `runs` are written.
pub fn db_styled(generation: u8, text: &[u8], count: u16, runs: &[ValueRun]) -> Vec<u8> {
    let run_size = if generation >= 6 { 18 } else { 12 };
    let mut value = Vec::new();
    be16(&mut value, 0x2000 | text.len() as u16);
    value.extend_from_slice(text);
    if text.len() % 2 == 1 {
        value.push(0);
    }
    be16(&mut value, count);
    for run in runs {
        let start = value.len();
        be32(&mut value, run.start);
        be16(&mut value, run.font);
        be16(&mut value, run.face);
        value.extend_from_slice(&[run.size, 0]);
        be16(&mut value, 0xffff); // no named style
        value.resize(start + run_size, 0);
    }
    let mut out = Vec::new();
    be16(&mut out, value.len() as u16);
    out.extend_from_slice(&value);
    out
}
