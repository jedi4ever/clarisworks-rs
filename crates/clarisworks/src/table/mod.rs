//! Spreadsheets and databases: the cell table (`CTAB` / `COLM` / `CHNK`)
//! owned by a spreadsheet or database `DSET` zone, cell values, formulas,
//! and the database field directory. Layout: `docs/format/tables.md`.

mod cell_table;
mod database;
mod db_value;
mod extended;
mod field;
mod field_defaults;
mod formula;
mod formula_text;
mod function_names;
mod list_zone;
mod number_format;
mod render;
mod sheet_cell;
mod spreadsheet;
mod value;

pub use database::Database;
pub use field::{DatabaseField, FieldKind};
pub use formula::{BinaryOp, CellRef, Expr, UnaryOp};
pub use formula_text::column_name;
pub use function_names::function_name;
pub use spreadsheet::Spreadsheet;
pub use value::{Cell, CellValue};

use crate::byte_reader::ByteReader;
use cell_table::parse_cell_table;

const KIND_SPREADSHEET: u8 = 2;
const KIND_DATABASE: u8 = 3;
/// Offsets from a `DSET` tag (see `docs/format/text-frames.md`).
const ZONE_SIZE_AT: usize = 4;
const ZONE_KIND_AT: usize = 20;
const ZONE_ID_AT: usize = 22;
const ZONE_MIN_SIZE: usize = 30;

/// A spreadsheet or database `DSET` zone.
struct TableZone {
    start: usize,
    end: usize,
    kind: u8,
    zone_id: u16,
}

/// Every spreadsheet and database in the file, in file order. A cell table
/// belongs to the last table zone that ends before it; each zone owns at most one.
pub fn find_tables(reader: &ByteReader, generation_byte: u8) -> (Vec<Spreadsheet>, Vec<Database>) {
    let zones: Vec<TableZone> = reader
        .find_tags(*b"DSET")
        .filter_map(|tag| table_zone(reader, tag))
        .collect();
    let mut spreadsheets = Vec::new();
    let mut databases = Vec::new();
    let mut owned = vec![false; zones.len()];
    for table in reader
        .find_tags(*b"CTAB")
        .filter_map(|tag| parse_cell_table(reader, tag))
    {
        let Some(index) = zones.iter().rposition(|zone| zone.end <= table.offset) else {
            continue;
        };
        if std::mem::replace(&mut owned[index], true) {
            continue;
        }
        let zone = &zones[index];
        if zone.kind == KIND_SPREADSHEET {
            let mut sheet = Spreadsheet::from_cell_table(reader, &table, zone.zone_id, generation_byte);
            sheet.column_widths = column_widths(reader, zone, generation_byte);
            spreadsheets.push(sheet);
        } else if let Some(db) =
            Database::from_cell_table(reader, &table, zone.end, zone.zone_id, generation_byte)
        {
            databases.push(db);
        }
    }
    (spreadsheets, databases)
}

/// Columns a spreadsheet zone sizes.
const COLUMNS: usize = 256;

/// The spreadsheet zone's column widths: one byte per column (units of 2 points) at +72
/// from the `DSET` tag in generations 1 and 6, +76 in 2–5; empty when the zone is shorter.
/// Source: libmwaw `ClarisWksSpreadsheet::readSpreadsheetZone`; corpus: one width
/// dominates every public spreadsheet at that offset.
fn column_widths(reader: &ByteReader, zone: &TableZone, generation_byte: u8) -> Vec<u8> {
    let at = zone.start + if matches!(generation_byte, 2..=5) { 76 } else { 72 };
    if at + COLUMNS > zone.end {
        return Vec::new();
    }
    reader.slice(at, COLUMNS).map(<[u8]>::to_vec).unwrap_or_default()
}

fn table_zone(reader: &ByteReader, tag: usize) -> Option<TableZone> {
    let size = reader.u32_at(tag.checked_add(ZONE_SIZE_AT)?)? as usize;
    let kind = reader.u8_at(tag + ZONE_KIND_AT)?;
    if size < ZONE_MIN_SIZE || reader.u8_at(tag + ZONE_KIND_AT + 1)? != 0 {
        return None;
    }
    if kind != KIND_SPREADSHEET && kind != KIND_DATABASE {
        return None;
    }
    let end = tag.checked_add(8)?.checked_add(size)?;
    reader.slice(tag, end - tag)?;
    Some(TableZone {
        start: tag,
        end,
        kind,
        zone_id: reader.u16_at(tag + ZONE_ID_AT)?,
    })
}
