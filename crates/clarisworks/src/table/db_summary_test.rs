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
        styled_values: Vec::new(),
        value_runs: Vec::new(),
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

fn id_of(name: &str) -> u8 {
    (0..=u8::MAX)
        .find(|&id| crate::table::function_names::function_name(id) == Some(name))
        .unwrap()
}

/// The database with field 2's formula replaced by `formula`.
fn with_formula(formula: Expr) -> Database {
    let mut db = database();
    db.fields[2].formula = Some(formula);
    db
}

#[test]
fn counts_averages_and_takes_the_extremes_of_a_field() {
    let over = |name: &str, field: u8| {
        let call = Expr::Function {
            id: id_of(name),
            args: vec![Expr::Field(field)],
        };
        with_formula(call).summary_value(2, &[0, 1, 2])
    };
    assert_eq!(over("COUNT", 0), Some(2.0));
    assert_eq!(over("AVERAGE", 0), Some(7.75));
    assert_eq!(over("MIN", 1), Some(1.0));
    assert_eq!(over("MAX", 1), Some(2.0));
    // Other functions, and an empty group's average, have no value.
    assert_eq!(over("ABS", 0), None);
    let average = Expr::Function {
        id: id_of("AVERAGE"),
        args: vec![Expr::Field(0)],
    };
    assert_eq!(with_formula(average).summary_value(2, &[2]), None);
}

#[test]
fn evaluates_literals_and_operators_around_sums() {
    use crate::table::expr::UnaryOp;
    let value = |e: Expr| with_formula(e).summary_value(2, &[0, 1, 2]);
    let b = Box::new;
    assert_eq!(value(Expr::Integer(3)), Some(3.0));
    assert_eq!(value(Expr::Unary(UnaryOp::Negate, b(sum(0)))), Some(-15.5));
    assert_eq!(value(Expr::Unary(UnaryOp::Group, b(sum(1)))), Some(3.0));
    assert_eq!(
        value(Expr::Unary(UnaryOp::Percent, b(Expr::Number(50.0)))),
        Some(0.5)
    );
    let binary = |op, l: Expr, r: Expr| value(Expr::Binary(op, b(l), b(r)));
    assert_eq!(binary(BinaryOp::Add, sum(0), sum(1)), Some(18.5));
    assert_eq!(binary(BinaryOp::Multiply, sum(1), Expr::Integer(2)), Some(6.0));
    assert_eq!(binary(BinaryOp::Divide, sum(1), Expr::Integer(2)), Some(1.5));
    assert_eq!(binary(BinaryOp::Divide, sum(1), Expr::Integer(0)), None);
    assert_eq!(binary(BinaryOp::Power, sum(1), Expr::Integer(2)), None);
    // A function over more than one field, and text, have no value.
    let two = Expr::Function {
        id: SUM,
        args: vec![Expr::Field(0), Expr::Field(1)],
    };
    assert_eq!(value(two), None);
    assert_eq!(value(Expr::Text(b"x".to_vec())), None);
}
