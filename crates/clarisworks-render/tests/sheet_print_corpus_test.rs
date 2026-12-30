//! Spreadsheets printed with their saved settings on the public corpus (`make corpus`;
//! skipped when absent). Page counts are AppleWorks 6's own prints in the emulator (ADR 0042).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;

fn corpus_file(relative: &str) -> Option<Vec<u8>> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files")
            .join(relative);
    let bytes = std::fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
    }
    bytes
}

#[test]
fn stationery_spreadsheets_print_as_many_pages_as_appleworks() {
    for (name, pages) in [
        ("Break-Even Analysis", 6),        // headings, across first
        ("Checkbook Balancer", 4),         // 16-point default rows, empty bordered rows
        ("Home Inventory CWK", 28),        // 13 saved row page breaks
        ("Mortgage Analyzer", 2),          // drawn objects right of the cells
        ("Personal Finance Statement", 9), // print range from row 15
    ] {
        let Some(bytes) = corpus_file(&format!("infinite-mac/ClarisWorks Stationery__{name}")) else {
            continue;
        };
        let doc = parse(&bytes).unwrap();
        assert!(doc.main_spreadsheet().unwrap().print.is_some(), "{name}");
        assert_eq!(
            build_pages(&doc, Encoding::MacRoman).unwrap().len(),
            pages,
            "{name}"
        );
    }
}

#[test]
fn print_settings_match_what_appleworks_printed() {
    let Some(bytes) = corpus_file("infinite-mac/ClarisWorks Stationery__Break-Even Analysis") else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    let print = doc.main_spreadsheet().unwrap().print.unwrap();
    assert!(print.row_headings && print.column_headings && !print.grid);
    assert_eq!((print.heading_height, print.heading_width), (14, 30));
    assert_eq!(print.range, None);
}
