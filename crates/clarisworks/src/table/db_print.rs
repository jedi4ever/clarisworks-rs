//! A database value as a layout field object prints it (`Database::printed_value`): its
//! number in the object's format, dates and times in their field's default when the format
//! is general, choices by name, text with its line breaks. Layout:
//! `docs/format/database.md`.

use crate::table::cell_format::{CellFormat, DateFormat, NumberFormat, TimeFormat};
use crate::table::field::FieldKind;
use crate::table::layout_field::LayoutField;
use crate::table::render::db_text_value;
use crate::table::value::{Cell, CellValue};
use crate::{Database, Encoding};

impl Database {
    /// The record at `record` (index into `records`) as `field` prints it; empty for a
    /// missing value or field.
    #[must_use]
    pub fn printed_value(&self, record: usize, field: &LayoutField, encoding: Encoding) -> String {
        let index = usize::from(field.field);
        match self.records.get(record).and_then(|r| r.get(index)) {
            Some(value) => self.printed(value, field, encoding),
            None => String::new(),
        }
    }

    /// `value` (a summary over records) as `field` prints it.
    #[must_use]
    pub fn printed_number(&self, value: f64, field: &LayoutField, encoding: Encoding) -> String {
        let number = CellValue::Number {
            value,
            raw: Vec::new(),
        };
        self.printed(&number, field, encoding)
    }

    fn printed(&self, value: &CellValue, field: &LayoutField, encoding: Encoding) -> String {
        let definition = self.fields.get(usize::from(field.field));
        let kind = definition.map_or(FieldKind::Text, |f| f.kind);
        let result_kind = definition.map_or(0, |f| f.result_kind);
        let mut format = field.format.unwrap_or_default();
        let general = matches!(format.number, NumberFormat::General | NumberFormat::Other(_));
        let is_date = kind == FieldKind::Date || (kind.is_computed() && result_kind == 2);
        let is_time = kind == FieldKind::Time || (kind.is_computed() && result_kind == 3);
        if general && is_date {
            format.number = NumberFormat::Date(DateFormat::Numeric);
        } else if general && is_time {
            format.number = NumberFormat::Time(TimeFormat::HourMinute12);
        }
        let numeric = matches!(
            kind,
            FieldKind::Number
                | FieldKind::Date
                | FieldKind::Time
                | FieldKind::Calculation
                | FieldKind::Summary
        );
        if numeric && value.shown().number().is_some() {
            return shown(value, format, encoding);
        }
        let text = db_text_value(value, definition, encoding);
        if matches!(kind, FieldKind::Date | FieldKind::Time) && value.shown().number().is_none() {
            return text;
        }
        text.replace('\r', "\n")
    }
}

fn shown(value: &CellValue, format: CellFormat, encoding: Encoding) -> String {
    let cell = Cell {
        row: 0,
        column: 0,
        value: value.clone(),
        offset: 0,
        style: None,
        format,
        font: None,
    };
    cell.shown_text(encoding)
}

#[cfg(test)]
mod tests {
    use crate::table::cell_format::{CellFormat, NumberFormat};
    use crate::table::field::{DatabaseField, FieldKind};
    use crate::table::layout_field::LayoutField;
    use crate::table::value::CellValue;
    use crate::{Database, Encoding};

    fn database(kind: FieldKind, value: CellValue) -> Database {
        Database {
            offset: 0,
            zone_id: 1,
            fields: vec![DatabaseField {
                name: b"f".to_vec(),
                kind,
                result_kind: 0,
                default_kind: 0,
                formula_tokens: Vec::new(),
                formula: None,
                formula_text: None,
                choices: Vec::new(),
            }],
            records: vec![vec![value]],
            record_rows: vec![0],
            layouts: Vec::new(),
            current_layout: None,
            record_order: Vec::new(),
            layout_fields: Vec::new(),
            record_pictures: Vec::new(),
            styled_values: Vec::new(),
            value_runs: Vec::new(),
        }
    }

    fn field(format: Option<CellFormat>) -> LayoutField {
        LayoutField {
            object_offset: 0,
            field: 0,
            flags: 0,
            font: None,
            style_id: None,
            format,
        }
    }

    fn number(value: f64) -> CellValue {
        CellValue::Number {
            value,
            raw: Vec::new(),
        }
    }

    #[test]
    fn prints_numbers_in_the_objects_format_and_dates_by_default_short() {
        let currency = CellFormat {
            number: NumberFormat::Currency,
            digits: 0,
            thousands: true,
            ..CellFormat::default()
        };
        let db = database(FieldKind::Number, number(3190.0));
        assert_eq!(
            db.printed_value(0, &field(Some(currency)), Encoding::MacRoman),
            "$3,190"
        );
        assert_eq!(db.printed_value(0, &field(None), Encoding::MacRoman), "3190");
        let db = database(FieldKind::Date, number(35_000.0));
        assert_eq!(db.printed_value(0, &field(None), Encoding::MacRoman), "10/29/99");
        assert_eq!(db.printed_value(1, &field(None), Encoding::MacRoman), "");
    }

    #[test]
    fn keeps_line_breaks_of_text() {
        let db = database(FieldKind::Text, CellValue::Text(b"a\rb".to_vec()));
        assert_eq!(db.printed_value(0, &field(None), Encoding::MacRoman), "a\nb");
    }
}
