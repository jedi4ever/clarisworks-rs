//! Error results print as AppleWorks prints them: `#DIV/0!` centred in a general cell
//! (emulator print of `Financial Statement Analysis`, page 14: x 237–270 in a column from
//! about 216 to 289).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};

#[test]
fn a_division_by_zero_is_centred_in_a_general_cell() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(6, &[2])),
        stored(0, 1, sheet_cell_v5(3, &pascal(b"a wider label below"))),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let table = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::Table(table) => Some(table),
            _ => None,
        })
        .expect("a table");
    let segment = &table.cells[0].lines[0].segments[0];
    assert_eq!(segment.text, "#DIV/0!");
    let column_centre = table.rect.x + table.column_widths[0] / 2.0;
    let off = segment.x + segment.width / 2.0 - column_centre;
    assert!(off.abs() < 2.0, "{segment:?} is {off} off its column's centre");
}
