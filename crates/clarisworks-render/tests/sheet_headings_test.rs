//! Row and column headings on a printed spreadsheet (ADR 0062): the stored heading size, or
//! AppleWorks's default (14 points tall, 30 wide) when the file stores none.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem};
use support::sheet_geometry::{sheet_with_print, PrintBytes};
use support::table::{pascal, sheet_cell_v5, stored};

/// Where the cells of a two-cell sheet print with headings shown (stored `height`, `width`),
/// or with none.
fn cells_rect(headings: Option<(u16, u16)>) -> Rect {
    let print = PrintBytes {
        size: (20, 10),
        range: [0; 4],
        flags: [0; 4],
        headings: (0, 0),
        default_row: 14,
    };
    let cells = [
        stored(0, 0, sheet_cell_v5(3, &pascal(b"Top"))),
        stored(1, 1, sheet_cell_v5(3, &pascal(b"Last"))),
    ];
    let mut doc = parse(&sheet_with_print(5, &print, &cells)).unwrap();
    let saved = doc.spreadsheets[0].print.as_mut().expect("print settings");
    if let Some((height, width)) = headings {
        (saved.column_headings, saved.row_headings) = (true, true);
        (saved.heading_height, saved.heading_width) = (height, width);
    }
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let mut tables = pages[0].items.iter().filter_map(|item| match item {
        RenderItem::Table(table) => Some(table.rect),
        _ => None,
    });
    tables.next_back().expect("the cells")
}

#[test]
fn headings_without_a_stored_size_take_the_default() {
    let plain = cells_rect(None);
    let headed = cells_rect(Some((0, 0)));
    assert!((headed.x - plain.x - 30.0).abs() < 0.01, "{plain:?} {headed:?}");
    assert!((headed.y - plain.y - 14.0).abs() < 0.01, "{plain:?} {headed:?}");
}

#[test]
fn headings_take_their_stored_size() {
    let plain = cells_rect(None);
    let headed = cells_rect(Some((20, 40)));
    assert!((headed.x - plain.x - 40.0).abs() < 0.01, "{plain:?} {headed:?}");
    assert!((headed.y - plain.y - 20.0).abs() < 0.01, "{plain:?} {headed:?}");
}
