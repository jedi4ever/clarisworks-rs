//! Spreadsheet cell fills are painted under the table grid.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{palette_color, parse, Encoding, Generation};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry};
use support::table_styles::{sheet_with_styles, with_column_widths};

#[test]
fn a_filled_cell_gets_a_rectangle_before_the_table() {
    let doc = parse(&sheet_with_styles()).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let items = &pages[0].items;
    let table_at = items
        .iter()
        .position(|item| matches!(item, RenderItem::Table(_)))
        .expect("table");
    let RenderItem::Table(table) = &items[table_at] else {
        unreachable!()
    };
    let fills: Vec<_> = items[..table_at]
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 1, "one filled cell");
    let expected = palette_color(Generation::AppleWorks6, 6).unwrap();
    let fill = fills[0].fill.unwrap();
    assert_eq!(
        (fill.red, fill.green, fill.blue),
        (expected.r, expected.g, expected.b)
    );
    let ShapeGeometry::Rectangle(rect) = fills[0].geometry else {
        panic!("rectangle")
    };
    // B1: the second column of the first row.
    assert!((rect.x - (table.rect.x + table.column_widths[0])).abs() < 0.01);
    assert!((rect.y - table.rect.y).abs() < 0.01);
    assert!((rect.width - table.column_widths[1]).abs() < 0.01);
}

#[test]
fn stored_column_widths_and_the_default_row_height_size_the_grid() {
    let doc = parse(&with_column_widths(sheet_with_styles(), 72, 50)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let table = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::Table(table) => Some(table),
            _ => None,
        })
        .expect("table");
    assert_eq!(table.column_widths, vec![72.0, 100.0]);
    assert_eq!(table.row_heights, vec![14.0]);
}
