//! Spreadsheets and databases: the cell table (`CTAB` / `COLM` / `CHNK`)
//! owned by a spreadsheet or database `DSET` zone, cell values, formulas,
//! and the database field directory. Layout: `docs/format/tables.md`.

mod cell_display;
mod cell_format;
mod cell_table;
mod database;
mod db_layout;
mod db_part;
mod db_print;
mod db_summary;
mod db_value;
mod expr;
pub(crate) mod extended;
mod field;
mod field_defaults;
mod format_codes;
mod formula;
mod formula_text;
mod function_names;
mod layout_field;
mod list_zone;
mod number_format;
mod printed_date;
mod render;
mod sheet_cell;
mod sheet_geometry;
mod sheet_print;
mod spreadsheet;
mod value;

pub use cell_format::{
    CellAlignment, CellFormat, DateFormat, NumberFormat, TimeFormat, BORDER_BOTTOM, BORDER_LEFT,
    BORDER_RIGHT, BORDER_TOP,
};
pub use database::Database;
pub use db_layout::DatabaseLayout;
pub use db_part::{LayoutPart, PartKind};
pub use field::{DatabaseField, FieldKind};
pub use formula::{BinaryOp, CellRef, Expr, UnaryOp};
pub use formula_text::column_name;
pub use function_names::function_name;
pub use layout_field::{read_layout_fields, resolve_layout_fields, LayoutField};
pub use sheet_print::{CellRange, SheetPrint};
pub use spreadsheet::Spreadsheet;
pub use value::{Cell, CellValue};

use crate::byte_reader::ByteReader;
pub(crate) use cell_format::parse_cell_formats;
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
    tag: usize,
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
            sheet.column_widths =
                sheet_geometry::read_column_widths(reader, zone.tag, zone.end, generation_byte);
            sheet.row_heights = sheet_geometry::read_row_heights(reader, table.end);
            sheet.print = sheet_print::read_sheet_print(reader, zone.tag, zone.end, generation_byte);
            if sheet.print.is_some() {
                sheet.row_breaks = sheet_geometry::read_row_breaks(reader, table.end);
            }
            spreadsheets.push(sheet);
        } else if let Some(mut db) =
            Database::from_cell_table(reader, &table, zone.end, zone.zone_id, generation_byte)
        {
            let lists = db_layout::read_layouts(reader, table.end);
            db.current_layout = db_layout::read_current_layout(reader, zone.tag)
                .map(usize::from)
                .filter(|&i| i < lists.layouts.len());
            db.layouts = lists.layouts;
            db.record_order = lists.record_rows;
            databases.push(db);
        }
    }
    (spreadsheets, databases)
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
        tag,
        end,
        kind,
        zone_id: reader.u16_at(tag + ZONE_ID_AT)?,
    })
}

/// Gives every v4–6 cell the format and font its style names (style lookup → definition →
/// `CELL` and `CHAR` records); cells whose style does not resolve keep the general format.
pub fn resolve_cell_styles(sheets: &mut [Spreadsheet], styles: &crate::style::Styles, generation_byte: u8) {
    if generation_byte < 4 {
        return;
    }
    let pick = |list: &[CellFormat], id: i16| usize::try_from(id).ok().and_then(|i| list.get(i)).copied();
    for cell in sheets.iter_mut().flat_map(|sheet| sheet.cells.iter_mut()) {
        let Some(style) = cell.style.and_then(|id| styles.sheet.style(id)) else {
            continue;
        };
        if let Some(format) = pick(&styles.cell_formats, style.cell_format_id) {
            cell.format = format;
        }
        cell.font = usize::try_from(style.char_style_id)
            .ok()
            .and_then(|id| styles.character_fonts.get(id))
            .copied();
    }
}
