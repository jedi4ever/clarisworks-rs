//! The high-level flow (ADR 0038), as an outside user writes it: open a file in one call,
//! inspect it, get the text and the tables.

mod support;

use clarisworks::{open, open_bytes, open_with, DocumentKind, Encoding, Error, Generation, Limits, Table};
use support::pict::{embedded, pict_v2};
use support::summary::file_with_summary;
use support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};
use support::table_db::{database_document, db_text};

fn hello() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("tests/fixtures/hello.cwk")
}

#[test]
fn opens_a_file_by_path_and_inspects_it() {
    let doc = open(hello()).unwrap();
    assert_eq!(doc.kind(), DocumentKind::WordProcessing);
    assert_eq!(doc.generation(), Generation::AppleWorks6);
    assert_eq!(doc.encoding(), Encoding::MacRoman);
    assert!(doc.text().starts_with("Hello from ClarisWorks.\n"));
    assert_eq!(doc.title(), None);
    assert!(!doc.has_tables());
    assert!(!doc.has_pictures());
    assert_eq!(doc.tables().len(), 0);
    assert!(doc.main_table().is_none());
}

#[test]
fn opens_bytes_under_the_default_limits() {
    let bytes = std::fs::read(hello()).unwrap();
    assert_eq!(open_bytes(&bytes).unwrap(), open(hello()).unwrap());
    assert!(matches!(open_bytes(b"%PDF-1.7"), Err(Error::Parse(_))));
}

#[test]
fn open_with_applies_the_given_limits_before_reading_the_file() {
    let mut tiny = Limits::default();
    tiny.max_file_bytes = 100;
    let err = open_with(hello(), &tiny).unwrap_err();
    assert!(matches!(err, Error::Limit(_)), "{err:?}");
    assert!(err.to_string().contains("100"), "{err}");
}

#[test]
fn a_missing_file_is_an_io_error_naming_nothing_private() {
    let err = open("/no/such/file.cwk").unwrap_err();
    assert!(matches!(err, Error::Io(_)), "{err:?}");
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn reads_the_title_from_the_summary() {
    let file = file_with_summary(5, [b"Budget", b"", b"", b"Ann", b"", b""]);
    let doc = open_bytes(&file).unwrap();
    assert_eq!(doc.title().as_deref(), Some("Budget"));
    assert_eq!(doc.author().as_deref(), Some("Ann"));
}

#[test]
fn tables_are_every_spreadsheet_then_every_database_with_file_names() {
    let cells = vec![stored(0, 0, sheet_cell_v5(3, &pascal(b"Name")))];
    let doc = open_bytes(&spreadsheet_document(5, &cells)).unwrap();
    assert!(doc.has_tables());
    let tables = doc.tables();
    assert_eq!(tables.len(), 1);
    let Table::Spreadsheet(sheet) = tables[0] else {
        panic!("not a spreadsheet");
    };
    assert_eq!(sheet.zone_id, 1);
    assert_eq!(tables[0].zone_id(), 1);
    assert_eq!(tables[0].file_name("budget"), "budget-sheet1.csv");
    assert_eq!(tables[0].to_csv(doc.encoding()), sheet.to_csv(Encoding::MacRoman));
    assert_eq!(doc.main_table(), Some(tables[0]));
}

#[test]
fn a_database_document_names_its_csv_db_and_is_its_own_main_table() {
    let fields: [(&[u8], u8); 1] = [(b"Name", 0)];
    let cells = vec![stored(0, 0, db_text(5, b"Ann"))];
    let doc = open_bytes(&database_document(5, &fields, &cells)).unwrap();
    let main = doc.main_table().expect("a database");
    assert!(matches!(main, Table::Database(_)));
    assert_eq!(
        main.file_name("people"),
        format!("people-db{}.csv", main.zone_id())
    );
    assert!(main.to_csv(Encoding::MacRoman).contains("Ann"));
}

#[test]
fn has_pictures_counts_embedded_pictures() {
    let mut bytes = support::header(5, 0, 600);
    bytes.extend_from_slice(&embedded(&pict_v2(40, 30)));
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    assert!(open_bytes(&bytes).unwrap().has_pictures());
}
