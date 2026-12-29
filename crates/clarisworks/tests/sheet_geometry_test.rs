//! Spreadsheet column widths and row heights.

mod support;

use clarisworks::parse;
use support::sheet_geometry::sheet_with_geometry;
use support::table::{pascal, sheet_cell_v5, stored};

fn widths() -> [u8; 256] {
    let mut widths = [36u8; 256];
    widths[0] = 62;
    widths[2] = 18;
    widths
}

#[test]
fn reads_widths_in_points_and_row_heights() {
    for generation in [5, 6] {
        let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"Title")))];
        let doc = parse(&sheet_with_geometry(
            generation,
            &widths(),
            &[(0, 24), (5, 30)],
            &cells,
        ))
        .unwrap();
        let sheet = doc.main_spreadsheet().unwrap();
        assert_eq!(sheet.column_widths.len(), 256, "generation {generation}");
        assert_eq!(sheet.column_width(0), 124.0);
        assert_eq!(sheet.column_width(1), 72.0);
        assert_eq!(sheet.column_width(2), 36.0);
        assert_eq!(sheet.row_heights, vec![(0, 24), (5, 30)]);
        assert_eq!(sheet.row_height(0), 24.0);
        assert_eq!(sheet.row_height(1), 14.0);
        assert_eq!(sheet.row_height(5), 30.0);
    }
}

#[test]
fn a_short_zone_gives_default_widths() {
    let doc = parse(&support::table::spreadsheet_document(
        5,
        &[stored(0, 0, sheet_cell_v5(3, &pascal(b"A")))],
    ))
    .unwrap();
    let sheet = doc.main_spreadsheet().unwrap();
    assert_eq!(sheet.column_widths, Vec::<u16>::new());
    assert_eq!(sheet.column_width(3), 72.0);
    assert_eq!(sheet.row_height(3), 14.0);
}

#[test]
fn truncating_never_panics() {
    let cells = [stored(0, 0, sheet_cell_v5(3, &pascal(b"Title")))];
    let file = sheet_with_geometry(5, &widths(), &[(0, 24)], &cells);
    for len in 0..file.len() {
        let _ = parse(&file[..len]);
    }
}
