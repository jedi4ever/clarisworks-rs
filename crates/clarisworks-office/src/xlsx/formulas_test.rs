use super::*;

fn cell(row: u32, column: u32, relative: bool) -> CellRef {
    CellRef {
        row,
        column,
        row_relative: relative,
        column_relative: relative,
    }
}

fn sheet() -> Translator {
    Translator {
        encoding: Encoding::MacRoman,
        row: None,
    }
}

fn function(id: u8, args: Vec<Expr>) -> Expr {
    Expr::Function { id, args }
}

#[test]
fn references_ranges_operators_and_literals() {
    let expr = Expr::Binary(
        BinaryOp::Concatenate,
        Box::new(Expr::Unary(
            UnaryOp::Group,
            Box::new(Expr::Binary(
                BinaryOp::Add,
                Box::new(Expr::Cell(cell(0, 0, true))),
                Box::new(Expr::Unary(
                    UnaryOp::Negate,
                    Box::new(Expr::Cell(cell(9, 27, false))),
                )),
            )),
        )),
        Box::new(Expr::Text(b"say \"hi\"".to_vec())),
    );
    assert_eq!(
        sheet().formula(Some(&expr)).unwrap(),
        "=(A1+-$AB$10)&\"say \"\"hi\"\"\""
    );
    let sum = function(
        0x49,
        vec![Expr::Range(cell(0, 1, true), cell(4, 1, true)), Expr::Number(0.5)],
    );
    assert_eq!(sheet().formula(Some(&sum)).unwrap(), "=SUM(B1:B5,0.5)");
    let percent = Expr::Binary(
        BinaryOp::Power,
        Box::new(Expr::Unary(UnaryOp::Percent, Box::new(Expr::Integer(5)))),
        Box::new(Expr::Integer(2)),
    );
    assert_eq!(sheet().formula(Some(&percent)).unwrap(), "=5%^2");
}

#[test]
fn renamed_missing_and_unknown_functions() {
    assert_eq!(
        sheet().formula(Some(&function(0x0b, vec![]))).unwrap(),
        "=CONCATENATE()"
    );
    assert_eq!(
        sheet().formula(Some(&function(0x61, vec![]))).unwrap(),
        "=COUNTA()"
    );
    assert_eq!(
        sheet().formula(Some(&function(0x0f, vec![]))),
        Err(Untranslated::Function("DATETOTEXT".into()))
    );
    assert_eq!(
        sheet().formula(Some(&function(0x50, vec![]))),
        Err(Untranslated::Function("#80".into()))
    );
    assert_eq!(sheet().formula(None), Err(Untranslated::Undecoded));
    assert_eq!(
        sheet().formula(Some(&Expr::Number(f64::NAN))),
        Err(Untranslated::Undecoded)
    );
}

#[test]
fn database_fields_become_cells_of_the_record_row() {
    let expr = Expr::Binary(
        BinaryOp::Multiply,
        Box::new(Expr::Field(2)),
        Box::new(Expr::Integer(3)),
    );
    let record = Translator {
        encoding: Encoding::MacRoman,
        row: Some(4),
    };
    assert_eq!(record.formula(Some(&expr)).unwrap(), "=C5*3");
    assert_eq!(sheet().formula(Some(&expr)), Err(Untranslated::Field));
    let comparisons = [
        (BinaryOp::Less, "<"),
        (BinaryOp::Greater, ">"),
        (BinaryOp::Equal, "="),
        (BinaryOp::LessOrEqual, "<="),
        (BinaryOp::GreaterOrEqual, ">="),
        (BinaryOp::NotEqual, "<>"),
        (BinaryOp::Subtract, "-"),
        (BinaryOp::Divide, "/"),
    ];
    for (op, text) in comparisons {
        let expr = Expr::Binary(op, Box::new(Expr::Integer(1)), Box::new(Expr::Integer(2)));
        assert_eq!(sheet().formula(Some(&expr)).unwrap(), format!("=1{text}2"));
    }
}
