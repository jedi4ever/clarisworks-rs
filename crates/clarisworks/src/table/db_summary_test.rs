use crate::table::expr::{BinaryOp, Expr};
use crate::table::field::{DatabaseField, FieldKind};
use crate::table::value::CellValue;
use crate::Database;

/// The `SUM` function id (libmwaw function table).
const SUM: u8 = 0x49;

fn field(kind: FieldKind, formula: Option<Expr>) -> DatabaseField {
    DatabaseField {
        name: b"f".to_vec(),
        kind,
        result_kind: 0,
        default_kind: 0,
        formula_tokens: Vec::new(),
        formula,
        formula_text: None,
        choices: Vec::new(),
    }
}

fn number(value: f64) -> CellValue {
    CellValue::Number {
        value,
        raw: Vec::new(),
    }
}

fn sum(field: u8) -> Expr {
    Expr::Function {
        id: SUM,
        args: vec![Expr::Field(field)],
    }
}

fn database() -> Database {
    let balance = Expr::Binary(BinaryOp::Subtract, Box::new(sum(0)), Box::new(sum(1)));
    Database {
        offset: 0,
        zone_id: 1,
        fields: vec![
            field(FieldKind::Number, None),
            field(FieldKind::Number, None),
            field(FieldKind::Summary, Some(sum(0))),
            field(FieldKind::Summary, Some(balance)),
        ],
        records: vec![
            vec![number(10.0), number(1.0)],
            vec![number(5.5), CellValue::Blank],
            vec![CellValue::Blank, number(2.0)],
        ],
        record_rows: vec![0, 1, 2],
        layouts: Vec::new(),
        current_layout: None,
        record_order: Vec::new(),
        layout_fields: Vec::new(),
        record_pictures: Vec::new(),
    }
}

#[test]
fn sums_a_field_over_the_group_and_does_arithmetic_on_sums() {
    let db = database();
    assert_eq!(db.summary_value(2, &[0, 1, 2]), Some(15.5));
    assert_eq!(db.summary_value(2, &[1]), Some(5.5));
    assert_eq!(db.summary_value(3, &[0, 1, 2]), Some(12.5));
    assert_eq!(db.summary_value(0, &[0]), None);
}
