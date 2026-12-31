//! Which record picture a multimedia field shows. The field's value is a picture id counted
//! from 1 into the `DataPict` entries (`docs/format/database.md`, Record pictures): in the
//! public `Product Brochure` the records valued 1–4 are the binoculars, the Oregon-coast
//! photo, the boots and the sunglasses, entries 0–3 in that order (entry 4, a tent, is not
//! referenced). libmwaw looks the value up as an entry index, one off (upstream-issues.md).

use crate::table::database::Database;
use crate::table::field::FieldKind;

impl Database {
    /// The index into `Document::pictures` of the picture in `record`'s multimedia field
    /// `field`; `None` for another kind of field, no value or an unknown id.
    #[must_use]
    pub fn record_picture(&self, record: usize, field: usize) -> Option<usize> {
        if self.fields.get(field)?.kind != FieldKind::Multimedia {
            return None;
        }
        let value = self.records.get(record)?.get(field)?.shown().number()?;
        if !(1.0..65_536.0).contains(&value) {
            return None;
        }
        // The id is stored as a float (libmwaw `ClarisWksDatabase`); round it back.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // checked range above
        let id = value.round() as usize;
        *self.record_pictures.get(id - 1)?
    }
}

#[cfg(test)]
mod tests {
    use crate::table::database::Database;
    use crate::table::field::{DatabaseField, FieldKind};
    use crate::table::value::CellValue;

    fn database(kind: FieldKind, value: f64) -> Database {
        Database {
            offset: 0,
            zone_id: 1,
            fields: vec![DatabaseField {
                name: b"Picture".to_vec(),
                kind,
                result_kind: 0,
                default_kind: 0,
                formula_tokens: Vec::new(),
                formula: None,
                formula_text: None,
                choices: Vec::new(),
            }],
            records: vec![vec![CellValue::Number {
                value,
                raw: Vec::new(),
            }]],
            record_rows: vec![0],
            layouts: Vec::new(),
            current_layout: None,
            record_order: Vec::new(),
            layout_fields: Vec::new(),
            record_pictures: vec![Some(7), None, Some(9)],
            styled_values: Vec::new(),
            value_runs: Vec::new(),
        }
    }

    #[test]
    fn a_picture_id_counts_from_one() {
        assert_eq!(database(FieldKind::Multimedia, 1.0).record_picture(0, 0), Some(7));
        assert_eq!(database(FieldKind::Multimedia, 3.0).record_picture(0, 0), Some(9));
        assert_eq!(database(FieldKind::Multimedia, 2.0).record_picture(0, 0), None);
        assert_eq!(database(FieldKind::Multimedia, 4.0).record_picture(0, 0), None);
        assert_eq!(database(FieldKind::Multimedia, -1.0).record_picture(0, 0), None);
        assert_eq!(database(FieldKind::Number, 1.0).record_picture(0, 0), None);
        assert_eq!(database(FieldKind::Multimedia, 1.0).record_picture(1, 0), None);
    }
}
