//! A database: its field directory and the records stored in its cell table
//! (one table column per field, one table row per record).

use crate::byte_reader::ByteReader;
use crate::table::cell_table::{CellTable, MAX_CELLS};
use crate::table::db_layout::DatabaseLayout;
use crate::table::db_value::{has_style_runs, parse_db_value, value_style_runs};
use crate::table::field::{parse_field_directory, DatabaseField};
use crate::table::field_defaults::read_field_defaults;
use crate::table::formula_text::formula_text;
use crate::table::layout_field::LayoutField;
use crate::table::render::{csv_line, db_csv_value, db_text_value};
use crate::table::value::CellValue;
use crate::CharRun;
use crate::Encoding;
use serde::Serialize;

/// One database (the document itself, or a database frame).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Database {
    /// File offset of the cell table.
    pub offset: usize,
    /// The owning `DSET` zone (1 = the document's own database).
    pub zone_id: u16,
    /// The fields, in definition order.
    pub fields: Vec<DatabaseField>,
    /// One entry per record, one value per field (missing values are `Blank`).
    /// Records are in cell-table row order, as libmwaw exports them.
    pub records: Vec<Vec<CellValue>>,
    /// The cell-table row each record was stored in.
    pub record_rows: Vec<u32>,
    /// The layouts, in stored order (`docs/format/database.md`); empty when not decoded.
    pub layouts: Vec<DatabaseLayout>,
    /// Index into `layouts` of the layout the document was saved in (and prints in).
    pub current_layout: Option<usize>,
    /// Cell-table rows of the records in their shown order (the record list); empty when
    /// not decoded.
    pub record_order: Vec<u32>,
    /// The field objects of every layout's graphics zone.
    pub layout_fields: Vec<LayoutField>,
    /// The record pictures (`DataPict` entries, stored order) as indexes into
    /// `Document::pictures`; `None` for an entry that does not validate. A multimedia field's
    /// value names one ([`Database::record_picture`]).
    pub record_pictures: Vec<Option<usize>>,
    /// Text values stored with their own style runs, as (record, field) in table order
    /// (`docs/format/database.md`, "Field fonts").
    pub styled_values: Vec<(usize, usize)>,
    /// The style runs stored with styled values in generations 4–6, by (record, field) in
    /// table order (`docs/format/database.md`, "Field fonts").
    pub value_runs: Vec<((usize, usize), Vec<CharRun>)>,
}

impl Database {
    /// Builds the database whose `DSET` zone ends at `zone_end`; `None`
    /// without a valid field directory there.
    pub(crate) fn from_cell_table(
        reader: &ByteReader,
        table: &CellTable,
        zone_end: usize,
        zone_id: u16,
        generation_byte: u8,
    ) -> Option<Self> {
        let (mut fields, after) = parse_field_directory(reader, zone_end, generation_byte)?;
        read_field_defaults(reader, after, &mut fields, generation_byte);
        let names: Vec<Vec<u8>> = fields.iter().map(|f| f.name.clone()).collect();
        let field_name = |index: u8| match names.get(usize::from(index)) {
            Some(name) => format!("'{}'", Encoding::MacRoman.decode(name)),
            None => format!("'field {index}'"),
        };
        for field in &mut fields {
            field.formula_text = field
                .formula
                .as_ref()
                .map(|expr| formula_text(expr, Encoding::MacRoman, &field_name));
        }
        let values: Vec<(u32, u32, CellValue)> = table
            .slots
            .iter()
            .filter_map(|slot| {
                Some((
                    slot.row,
                    slot.column,
                    parse_db_value(reader, slot, generation_byte)?,
                ))
            })
            .collect();
        let mut record_rows: Vec<u32> = values.iter().map(|(row, _, _)| *row).collect();
        record_rows.sort_unstable();
        record_rows.dedup();
        let width = values
            .iter()
            .map(|(_, column, _)| *column as usize + 1)
            .max()
            .unwrap_or(0)
            .max(fields.len());
        // Bound the grid: records * width never exceeds the cell cap.
        record_rows.truncate(MAX_CELLS / width.max(1));
        let mut records = vec![vec![CellValue::Blank; width]; record_rows.len()];
        for (row, column, value) in values {
            if let Ok(index) = record_rows.binary_search(&row) {
                records[index][column as usize] = value;
            }
        }
        let mut styled_values: Vec<(usize, usize)> = table
            .slots
            .iter()
            .filter(|slot| has_style_runs(reader, slot, generation_byte))
            .filter_map(|slot| Some((record_rows.binary_search(&slot.row).ok()?, slot.column as usize)))
            .collect();
        styled_values.sort_unstable();
        let mut value_runs: Vec<((usize, usize), Vec<CharRun>)> = table
            .slots
            .iter()
            .filter_map(|slot| {
                let record = record_rows.binary_search(&slot.row).ok()?;
                Some((
                    (record, slot.column as usize),
                    value_style_runs(reader, slot, generation_byte)?,
                ))
            })
            .collect();
        value_runs.sort_unstable_by_key(|(at, _)| *at);
        Some(Database {
            offset: table.offset,
            zone_id,
            fields,
            records,
            record_rows,
            layouts: Vec::new(),
            current_layout: None,
            record_order: Vec::new(),
            layout_fields: Vec::new(),
            record_pictures: Vec::new(),
            styled_values,
            value_runs,
        })
    }

    /// Field names, then one line per record. Dates are written as
    /// `YYYY-MM-DD`, choices as their text.
    #[must_use]
    pub fn to_csv(&self, encoding: Encoding) -> String {
        let width = self.records.first().map_or(self.fields.len(), Vec::len);
        let header: Vec<String> = (0..width)
            .map(|i| {
                self.fields
                    .get(i)
                    .map_or_else(String::new, |f| encoding.decode(&f.name))
            })
            .collect();
        let mut out = csv_line(&header);
        for record in &self.records {
            let values: Vec<String> = record
                .iter()
                .enumerate()
                .map(|(i, value)| db_csv_value(value, self.fields.get(i), encoding))
                .collect();
            out.push_str(&csv_line(&values));
        }
        out
    }

    /// Records as tab-separated lines, values written like libmwaw's text output.
    #[must_use]
    pub fn to_text(&self, encoding: Encoding) -> String {
        self.records
            .iter()
            .map(|record| {
                record
                    .iter()
                    .enumerate()
                    .map(|(i, value)| db_text_value(value, self.fields.get(i), encoding))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
