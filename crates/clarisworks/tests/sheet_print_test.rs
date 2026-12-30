//! Spreadsheet print settings: document size, print range, display options, heading sizes.

mod support;

use clarisworks::{parse, CellRange};
use support::sheet_geometry::{sheet_with_breaks, sheet_with_print, PrintBytes};
use support::table::{pascal, sheet_cell_v5, stored};

fn settings(range: [u16; 4], flags: [u8; 4]) -> PrintBytes {
    PrintBytes {
        size: (500, 40),
        range,
        flags,
        headings: (14, 30),
        default_row: 16,
    }
}

#[test]
fn reads_the_print_range_options_and_heading_sizes() {
    for generation in [4, 5] {
        let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"Title")))];
        let file = sheet_with_print(generation, &settings([14, 0, 125, 8], [1, 0, 1, 1]), &cells);
        let sheet = parse(&file).unwrap().main_spreadsheet().unwrap().clone();
        let print = sheet.print.expect("print settings");
        assert_eq!((print.rows, print.columns), (500, 40));
        assert_eq!(
            print.range,
            Some(CellRange {
                top: 14,
                left: 0,
                bottom: 125,
                right: 8
            })
        );
        assert!(print.grid && print.column_headings && print.row_headings);
        assert_eq!((print.heading_height, print.heading_width), (14, 30));
        assert_eq!(print.default_row_height, 16);
    }
}

#[test]
fn a_single_cell_is_no_print_range_and_flags_may_be_off() {
    let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"A")))];
    let file = sheet_with_print(5, &settings([46, 2, 46, 2], [0, 0, 1, 0]), &cells);
    let print = parse(&file).unwrap().main_spreadsheet().unwrap().print.unwrap();
    assert_eq!(print.range, None);
    assert!(!print.grid && print.column_headings && !print.row_headings);
}

#[test]
fn other_generations_have_no_print_settings() {
    let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"A")))];
    let file = sheet_with_print(6, &settings([0, 0, 5, 5], [1, 0, 1, 1]), &cells);
    assert_eq!(parse(&file).unwrap().main_spreadsheet().unwrap().print, None);
}

#[test]
fn truncating_never_panics() {
    let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"Title")))];
    let file = sheet_with_print(5, &settings([0, 0, 3, 3], [1, 0, 1, 1]), &cells);
    for len in 0..file.len() {
        let _ = parse(&file[..len]);
    }
}

#[test]
fn reads_the_rows_page_breaks_come_before() {
    let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"A")))];
    let file = sheet_with_breaks(&settings([0; 4], [0; 4]), &cells, &[39, 79]);
    let sheet = parse(&file).unwrap().main_spreadsheet().unwrap().clone();
    assert_eq!(sheet.row_breaks, vec![39, 79]);
    let unsorted = sheet_with_breaks(&settings([0; 4], [0; 4]), &cells, &[79, 39]);
    let sheet = parse(&unsorted).unwrap().main_spreadsheet().unwrap().clone();
    assert_eq!(sheet.row_breaks, Vec::<u16>::new());
}
