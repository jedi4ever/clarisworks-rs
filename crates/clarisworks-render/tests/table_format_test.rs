//! Spreadsheet cells in the PDF show their number format and alignment.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, TextBlock};
use support::cell_format::{cell_format_record, styled_cell_v5, styled_spreadsheet};
use support::table::{pascal, stored};

fn cells_of(bytes: &[u8]) -> Vec<TextBlock> {
    let doc = parse(bytes).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Table(table) => Some(table.cells.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn text(cell: &TextBlock) -> String {
    cell.lines
        .iter()
        .flat_map(|l| l.segments.iter().map(|s| s.text.as_str()))
        .collect()
}

#[test]
fn cells_show_formatted_numbers_and_their_alignment() {
    let cells = [
        stored(0, 0, styled_cell_v5(1, 0, &1234i32.to_be_bytes())),
        stored(0, 1, styled_cell_v5(3, 1, &pascal(b"Mid"))),
        stored(1, 1, styled_cell_v5(1, 2, &34_352i32.to_be_bytes())),
    ];
    let formats = [
        cell_format_record(1, 2, 0, true, false),
        cell_format_record(0, 0, 2, false, false),
        cell_format_record(7, 0, 1, false, false),
    ];
    let cells = cells_of(&styled_spreadsheet(&cells, &formats));
    let texts: Vec<String> = cells.iter().map(text).collect();
    assert!(texts.contains(&"$1,234.00".to_string()), "{texts:?}");
    assert!(texts.contains(&"January 19, 1998".to_string()), "{texts:?}");
    let mid = &cells[texts.iter().position(|t| t == "Mid").unwrap()];
    let segment = &mid.lines[0].segments[0];
    let centre = segment.x + segment.width / 2.0;
    assert!(
        (centre - (mid.rect.x + mid.rect.width / 2.0)).abs() < 2.0,
        "{segment:?} {:?}",
        mid.rect
    );
    let date = &cells[texts.iter().position(|t| t.starts_with("January")).unwrap()];
    let segment = &date.lines[0].segments[0];
    assert!(segment.x - date.rect.x < 4.0, "left-aligned date");
}

#[test]
fn cells_use_the_font_of_their_style() {
    let cells = [stored(0, 0, styled_cell_v5(1, 0, &1234i32.to_be_bytes()))];
    let cells = cells_of(&styled_spreadsheet(
        &cells,
        &[cell_format_record(0, 0, 0, false, false)],
    ));
    let style = &cells[0].lines[0].segments[0].style;
    assert!(style.bold);
    assert!((style.size - 10.0).abs() < 0.01);
    assert_eq!(
        style.color,
        clarisworks_render::style::Rgb {
            red: 0,
            green: 0x99,
            blue: 0xff
        }
    );
}
