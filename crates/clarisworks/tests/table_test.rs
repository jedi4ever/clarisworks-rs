mod support;

use clarisworks::{parse, CellValue, Encoding, FieldKind};
use support::table::{
    extended, formula_cell_v1, formula_cell_v5, pascal, sheet_cell_v1, sheet_cell_v5, spreadsheet_document,
    stored,
};
use support::table_db::{database_document, db_number, db_text};

#[test]
fn reads_text_and_number_cells_of_a_generation_5_spreadsheet() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(3, &pascal(b"Name"))),
        stored(1, 0, sheet_cell_v5(2, &extended(-200))),
        stored(1, 70, sheet_cell_v5(0, &7i16.to_be_bytes())),
        stored(2, 1, sheet_cell_v5(7, &[])),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).expect("parse");
    assert_eq!(doc.spreadsheets.len(), 1);
    let sheet = &doc.spreadsheets[0];
    assert_eq!(sheet.zone_id, 1);
    let found: Vec<_> = sheet.cells.iter().map(|c| (c.row, c.column)).collect();
    assert_eq!(found, vec![(0, 0), (0, 1), (1, 2), (70, 1)]);
    assert_eq!(sheet.cells[0].value, CellValue::Text(b"Name".to_vec()));
    assert_eq!(sheet.cells[1].value.number(), Some(-200.0));
    assert_eq!(sheet.cells[2].value, CellValue::Blank);
    assert_eq!(sheet.cells[3].value.number(), Some(7.0));
}

#[test]
fn reads_a_formula_with_its_cached_result() {
    // =B1+1 stored in C1 with a relative reference to the cell two to the left... B1 is one left.
    let tokens = [0x07, 0x13, 0x80, 0x00, 0xff, 0xff, 0x10, 0x00, 0x01];
    let cells = vec![
        stored(1, 0, sheet_cell_v5(0, &2i16.to_be_bytes())),
        stored(2, 0, formula_cell_v5(&tokens, 0, &3i16.to_be_bytes())),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let CellValue::Formula { text, cached, .. } = &doc.spreadsheets[0].cells[1].value else {
        panic!("not a formula");
    };
    assert_eq!(text.as_deref(), Some("=B1+1"));
    assert_eq!(cached.as_deref().and_then(CellValue::number), Some(3.0));
}

#[test]
fn reads_generation_1_cells() {
    let tokens = [0x09, 0x13, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x02];
    let cells = vec![
        stored(0, 0, sheet_cell_v1(0, &5i16.to_be_bytes())),
        stored(0, 1, sheet_cell_v1(3, &pascal(b"hi"))),
        stored(0, 2, formula_cell_v1(&tokens, 2, &extended(10))),
    ];
    let doc = parse(&spreadsheet_document(1, &cells)).unwrap();
    let sheet = &doc.spreadsheets[0];
    assert_eq!(sheet.cells[0].value.number(), Some(5.0));
    assert_eq!(sheet.cells[1].value, CellValue::Text(b"hi".to_vec()));
    let CellValue::Formula { text, cached, .. } = &sheet.cells[2].value else {
        panic!("not a formula");
    };
    assert_eq!(text.as_deref(), Some("=$A$1*2"));
    assert_eq!(cached.as_deref().and_then(CellValue::number), Some(10.0));
}

#[test]
fn spreadsheet_csv_fills_the_grid_from_a1() {
    let cells = vec![
        stored(1, 0, sheet_cell_v5(3, &pascal(b"a,b"))),
        stored(0, 2, sheet_cell_v5(0, &4i16.to_be_bytes())),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    assert_eq!(
        doc.spreadsheets[0].to_csv(Encoding::MacRoman),
        ",\"a,b\"\n,\n4,\n"
    );
}

#[test]
fn reads_database_fields_and_records() {
    let fields: [(&[u8], u8); 2] = [(b"Name", 0), (b"Age", 1)];
    for generation in [1u8, 2, 5] {
        let cells = vec![
            stored(0, 0, db_text(generation, b"Ann")),
            stored(1, 0, db_number(generation, 42)),
            stored(0, 3, db_text(generation, b"Bob")),
        ];
        let doc = parse(&database_document(generation, &fields, &cells)).unwrap();
        assert_eq!(doc.databases.len(), 1, "generation {generation}");
        let db = &doc.databases[0];
        let names: Vec<_> = db.fields.iter().map(|f| f.name.clone()).collect();
        assert_eq!(names, vec![b"Name".to_vec(), b"Age".to_vec()]);
        assert_eq!(db.fields[1].kind, FieldKind::Number);
        assert_eq!(db.records.len(), 2);
        assert_eq!(db.records[0][0], CellValue::Text(b"Ann".to_vec()));
        assert_eq!(db.records[0][1].number(), Some(42.0));
        assert_eq!(db.records[1][1], CellValue::Blank);
        assert_eq!(db.to_csv(Encoding::MacRoman), "Name,Age\nAnn,42\nBob,\n");
    }
}

#[test]
fn database_dates_count_days_from_1904() {
    let fields: [(&[u8], u8); 1] = [(b"When", 2)];
    let cells = vec![stored(0, 0, db_number(5, 366))];
    let doc = parse(&database_document(5, &fields, &cells)).unwrap();
    assert_eq!(doc.databases[0].to_csv(Encoding::MacRoman), "When\n1905-01-01\n");
}

#[test]
fn database_times_and_checkboxes_are_written_as_shown() {
    let fields: [(&[u8], u8); 2] = [(b"At", 3), (b"Done", 5)];
    let mut half_day = db_number(5, 1);
    half_day[4..].copy_from_slice(&[0x3f, 0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0]);
    let cells = vec![stored(0, 0, half_day), stored(1, 0, db_number(5, 1))];
    let doc = parse(&database_document(5, &fields, &cells)).unwrap();
    assert_eq!(doc.databases[0].fields[1].kind, FieldKind::Checkbox);
    assert_eq!(
        doc.databases[0].to_csv(Encoding::MacRoman),
        "At,Done\n12:00:00,TRUE\n"
    );
}

#[test]
fn table_documents_render_as_tab_separated_text() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(3, &pascal(b"x"))),
        stored(1, 1, sheet_cell_v5(2, &extended(12))),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "x\t\n\t12");
}

#[test]
fn a_column_zone_longer_than_its_markers_is_skipped_by_its_length() {
    // Corpus: one COLM stores 16 bytes after its group markers (docs/DEAD-ENDS.md).
    let cells = vec![
        stored(0, 0, sheet_cell_v5(0, &1i16.to_be_bytes())),
        stored(1, 0, sheet_cell_v5(0, &2i16.to_be_bytes())),
    ];
    let mut bytes = spreadsheet_document(5, &cells);
    let colm = bytes.windows(4).position(|w| w == b"COLM").unwrap();
    bytes[colm - 1] += 4;
    bytes.splice(colm + 12..colm + 12, [0xff; 4]);
    let ctab = bytes.windows(4).position(|w| w == b"CTAB").unwrap();
    bytes[ctab - 7] += 4;
    let doc = parse(&bytes).unwrap();
    let values: Vec<_> = doc.spreadsheets[0]
        .cells
        .iter()
        .map(|c| c.value.number())
        .collect();
    assert_eq!(values, vec![Some(1.0), Some(2.0)]);
}

#[test]
fn never_panics_on_truncated_tables() {
    let tokens = [0x16, 0x49, 0x01, 0x14, 0, 0, 0, 0, 0, 3, 0, 0];
    let sheet = spreadsheet_document(
        5,
        &[
            stored(0, 0, formula_cell_v5(&tokens, 2, &extended(1))),
            stored(3, 9, sheet_cell_v5(3, &pascal(b"text"))),
        ],
    );
    let fields: [(&[u8], u8); 1] = [(b"F", 0)];
    let db = database_document(2, &fields, &[stored(0, 0, db_text(2, b"v"))]);
    for bytes in [sheet, db] {
        for len in 0..bytes.len() {
            let _ = parse(&bytes[..len]);
        }
    }
}
