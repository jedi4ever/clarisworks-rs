use super::*;
use crate::test_doc::{
    cell, database_document, empty_document, field, number, sheet_document, WORD_PROCESSING,
};
use clarisworks::{CellFormat, CellRef, CellValue, DateFormat, Expr, FieldKind, NumberFormat};
use std::io::Read;

fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
    text
}

fn formula(expr: Expr, cached: CellValue) -> CellValue {
    CellValue::Formula {
        tokens: Vec::new(),
        expr: Some(expr),
        text: None,
        cached: Some(Box::new(cached)),
    }
}

fn num(value: f64) -> CellValue {
    CellValue::Number {
        value,
        raw: Vec::new(),
    }
}

fn a1(row: u32) -> CellRef {
    CellRef {
        row,
        column: 0,
        row_relative: true,
        column_relative: true,
    }
}

#[test]
fn a_spreadsheet_keeps_types_formats_and_the_formulas_excel_reads() {
    let date = CellFormat {
        number: NumberFormat::Date(DateFormat::Numeric),
        ..CellFormat::default()
    };
    let sum = Expr::Function {
        id: 0x49,
        args: vec![Expr::Range(a1(0), a1(1))],
    };
    let text_of_date = Expr::Function {
        id: 0x0f,
        args: vec![],
    };
    let plain = CellFormat::default();
    let doc = sheet_document(vec![
        number(0, 0, 2.0, plain),
        cell(0, 1, CellValue::Text(b"Caf\x8e".to_vec()), plain),
        number(1, 0, 35_000.0, date),
        cell(1, 1, CellValue::Boolean(true), plain),
        cell(2, 0, formula(sum, num(35_002.0)), plain),
        cell(2, 1, formula(text_of_date, CellValue::Text(b"x".to_vec())), plain),
        cell(3, 0, CellValue::Error(2), plain),
        cell(3, 1, CellValue::Blank, plain),
    ]);
    let (bytes, report) = write_xlsx(&doc, &OfficeOptions::default()).unwrap();
    assert_eq!(
        (
            report.sheets,
            report.cells,
            report.formulas,
            report.formulas_translated
        ),
        (1, 8, 2, 1)
    );
    assert_eq!(report.untranslated.get("function DATETOTEXT"), Some(&1));
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml");
    assert!(sheet.contains("<f>SUM(A1:A2)</f><v>35002</v>"), "{sheet}");
    assert!(
        sheet.contains("<v>36462</v>"),
        "the date moved to 1900 days: {sheet}"
    );
    assert!(sheet.contains("t=\"b\""), "{sheet}");
    assert!(sheet.contains("#DIV/0!"), "{sheet}");
    assert!(part(&bytes, "xl/sharedStrings.xml").contains("Café"));
    assert!(part(&bytes, "xl/styles.xml").contains("mm/dd/yy"));
    assert!(part(&bytes, "docProps/core.xml").contains("1980-01-01"));
    assert_eq!(
        bytes,
        write_xlsx(&doc, &OfficeOptions::default()).unwrap().0,
        "deterministic"
    );
}

#[test]
fn a_database_has_a_header_row_typed_fields_and_calculations_over_its_row() {
    let mut total = field("Total", FieldKind::Calculation);
    total.formula = Some(Expr::Binary(
        clarisworks::BinaryOp::Multiply,
        Box::new(Expr::Field(0)),
        Box::new(Expr::Integer(2)),
    ));
    let doc = database_document(
        vec![
            field("Count", FieldKind::Number),
            field("Born", FieldKind::Date),
            field("At", FieldKind::Time),
            total,
        ],
        vec![vec![num(3.0), num(100.0), num(43_200.0), num(6.0)]],
    );
    let now = clarisworks_render::ConversionTime {
        year: 2026,
        month: 7,
        day: 3,
        hour: 9,
        minute: 5,
        second: 0,
    };
    let (bytes, report) = write_xlsx(&doc, &OfficeOptions::default().now(now)).unwrap();
    assert_eq!((report.formulas, report.formulas_translated), (1, 1));
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml");
    assert!(sheet.contains("<f>A2*2</f><v>6</v>"), "{sheet}");
    assert!(
        sheet.contains("<v>1562</v>") && sheet.contains("<v>0.5</v>"),
        "{sheet}"
    );
    assert!(part(&bytes, "xl/workbook.xml").contains("name=\"Database\""));
    assert!(part(&bytes, "xl/sharedStrings.xml").contains("Born"));
    assert!(part(&bytes, "docProps/core.xml").contains("2026-07-03T09:05:00Z"));
}

#[test]
fn a_document_without_tables_has_no_workbook() {
    let doc = empty_document(WORD_PROCESSING);
    assert_eq!(
        write_xlsx(&doc, &OfficeOptions::default()),
        Err(OfficeError::NoTables)
    );
}
