//! How far down and right a spreadsheet without a print range prints: to its last stored
//! cell within the document size, not to the cell table's recorded extent (AppleWorks's
//! prints of the public `Fin Ratio Analysis`: cells to row 66 of a 67-row document whose
//! cell table records row 128; it prints rows 1–66).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use support::sheet_geometry::{sheet_with_print, PrintBytes};
use support::table::{pascal, sheet_cell_v5, stored};

fn printed_rows(recorded_rows: u16, document_rows: u16) -> usize {
    let print = PrintBytes {
        size: (document_rows, 10),
        range: [0; 4],
        flags: [0; 4],
        headings: (0, 0),
        default_row: 14,
    };
    let cells = [
        stored(0, 0, sheet_cell_v5(3, &pascal(b"Top"))),
        stored(1, 2, sheet_cell_v5(3, &pascal(b"Last"))),
    ];
    let mut doc = parse(&sheet_with_print(5, &print, &cells)).unwrap();
    doc.spreadsheets[0].max_row = recorded_rows;
    build_pages(&doc, Encoding::MacRoman)
        .unwrap()
        .iter()
        .flat_map(|page| &page.items)
        .filter_map(|item| match item {
            RenderItem::Table(table) => Some(table.row_heights.len()),
            _ => None,
        })
        .sum()
}

#[test]
fn prints_to_the_last_stored_cell_not_the_recorded_extent() {
    assert_eq!(printed_rows(40, 500), 3);
}

#[test]
fn the_document_size_still_limits_the_rows() {
    assert_eq!(printed_rows(40, 2), 2);
}
