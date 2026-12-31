//! The font a database field object prints its value in (ADR 0063).
//!
//! A field object stores a font, face and size, and AppleWorks 6 prints its value in them,
//! except in a generation 2–3 database whose cell table holds text stored with its own style
//! runs: there every value prints in Helvetica 12 whatever the field object or the runs say
//! (public `Medical CW2DBase`, `Dark Side`; patched copies with Times or 18-point field
//! objects print the same), and the face is carried over: a value prints in the face of the
//! field drawn before it (the previous non-empty field, across records and pages), a styled
//! value prints plain and passes plain on (`Medical CW2DBase`: 8,985 of 9,047 values).
//! In generations 4–6 a styled value prints in its first run's font and size, in the field
//! object's face and colour (ADR 0068; public `Making a Presentation`: runs of 30 and 16
//! points in 24-point fields print at 30 and 16).

use clarisworks::{CharRun, Database, Document, Face, Generation, LayoutField};
use std::cell::Cell;

/// The classic font number of Helvetica, AppleWorks's default text font.
const HELVETICA: u16 = 21;
/// AppleWorks's default text size.
const DEFAULT_SIZE: u8 = 12;

/// The fonts one printed database's field values use, in drawing order.
#[derive(Debug)]
pub struct FieldFonts {
    /// Every value in Helvetica 12 with the face carried over (see the module doc).
    default_style: bool,
    /// The face the next carried value prints in.
    carried: Cell<Face>,
}

impl FieldFonts {
    /// The rule for `db`, a database of `doc`.
    #[must_use]
    pub fn new(doc: &Document, db: &Database) -> Self {
        Self {
            default_style: doc.header.generation == Generation::ClarisWorks2To3
                && !db.styled_values.is_empty(),
            carried: Cell::new(Face(0)),
        }
    }

    /// The font `field` prints `record`'s value in; `drawn` says whether the value draws
    /// text (an empty value leaves the carried face as it is).
    #[must_use]
    pub fn font(&self, db: &Database, field: &LayoutField, record: usize, drawn: bool) -> Option<CharRun> {
        let own = field.font?;
        let at = (record, usize::from(field.field));
        let first_run = db
            .value_runs
            .binary_search_by_key(&at, |(at, _)| *at)
            .ok()
            .and_then(|index| db.value_runs[index].1.first());
        if let Some(run) = first_run {
            let (font_id, size, style) = (run.font_id, run.size, run.style);
            return Some(CharRun {
                font_id,
                size,
                style,
                ..own
            });
        }
        if !self.default_style {
            return Some(own);
        }
        let styled = db
            .styled_values
            .binary_search(&(record, usize::from(field.field)))
            .is_ok();
        let face = if styled { Face(0) } else { self.carried.get() };
        if drawn {
            self.carried.set(if styled { Face(0) } else { own.face });
        }
        Some(CharRun {
            font_id: HELVETICA,
            size: DEFAULT_SIZE,
            face,
            ..own
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Face, FieldFonts, HELVETICA};
    use clarisworks::{CharRun, Database, LayoutField};
    use std::cell::Cell;

    fn field(index: u16, face: u16) -> LayoutField {
        LayoutField {
            object_offset: 0,
            field: index,
            flags: 0,
            font: Some(CharRun {
                start: 0,
                font_id: 14,
                face: Face(face),
                size: 10,
                color: None,
                line_face: 0,
                style: None,
            }),
            style_id: None,
            format: None,
        }
    }

    #[test]
    fn carries_the_face_of_the_field_drawn_before_and_resets_after_styled_values() {
        let db = Database {
            styled_values: vec![(1, 0)],
            ..Database::default()
        };
        let fonts = FieldFonts {
            default_style: true,
            carried: Cell::new(Face(0)),
        };
        let bold = field(0, 1);
        let plain = field(1, 0);
        let face =
            |f: &LayoutField, record: usize, drawn: bool| fonts.font(&db, f, record, drawn).unwrap().face.0;
        assert_eq!(face(&bold, 0, true), 0); // nothing drawn before
        assert_eq!(face(&plain, 0, false), 1); // empty: prints nothing, carries nothing
        assert_eq!(face(&plain, 0, true), 1); // the bold field's face
        assert_eq!(face(&bold, 0, true), 0);
        assert_eq!(face(&bold, 1, true), 0); // a styled value prints plain ...
        assert_eq!(face(&plain, 1, true), 0); // ... and passes plain on
        let run = fonts.font(&db, &plain, 0, true).unwrap();
        assert_eq!((run.font_id, run.size), (HELVETICA, 12));
    }

    #[test]
    fn other_databases_print_the_field_objects_own_font() {
        let db = Database::default();
        let fonts = FieldFonts {
            default_style: false,
            carried: Cell::new(Face(0)),
        };
        let run = fonts.font(&db, &field(0, 1), 0, true).unwrap();
        assert_eq!((run.font_id, run.size, run.face.0), (14, 10, 1));
    }

    #[test]
    fn a_styled_value_of_generation_4_to_6_prints_at_its_runs_size() {
        let own = CharRun {
            font_id: 20,
            size: 16,
            ..CharRun::default()
        };
        let db = Database {
            value_runs: vec![((1, 0), vec![own])],
            ..Database::default()
        };
        let fonts = FieldFonts {
            default_style: false,
            carried: Cell::new(Face(0)),
        };
        let run = fonts.font(&db, &field(0, 1), 1, true).unwrap();
        assert_eq!((run.font_id, run.size, run.face.0), (20, 16, 1));
        let other = fonts.font(&db, &field(0, 1), 0, true).unwrap();
        assert_eq!((other.font_id, other.size), (14, 10));
    }
}
