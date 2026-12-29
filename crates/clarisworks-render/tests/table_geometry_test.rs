//! Spreadsheet tables in the PDF use the stored column widths and row heights.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, TableItem};
use support::sheet_geometry::sheet_with_geometry;
use support::table::{pascal, sheet_cell_v5, stored};

fn table(bytes: &[u8]) -> TableItem {
    let pages = build_pages(&parse(bytes).unwrap(), Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::Table(table) => Some(table.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn columns_and_rows_take_their_stored_size_and_hidden_rows_vanish() {
    let mut widths = [36u8; 256];
    widths[0] = 62;
    widths[1] = 20;
    let cells: Vec<_> = (0..4u16)
        .flat_map(|row| {
            [
                stored(0, row, sheet_cell_v5(3, &pascal(b"A"))),
                stored(1, row, sheet_cell_v5(3, &pascal(b"B"))),
            ]
        })
        .collect();
    let table = table(&sheet_with_geometry(5, &widths, &[(1, 30), (2, 0)], &cells));
    assert_eq!(table.column_widths, vec![124.0, 40.0]);
    assert_eq!(table.row_heights, vec![14.0, 30.0, 14.0]);
    assert_eq!(table.cells.len(), 6, "the hidden row's cells are not drawn");
}
