//! Printed spreadsheet text that spills over empty cells across a page's column band: clipped
//! at the band's end on its own page, continued on the next band's page (AppleWorks's print
//! of the public `Sales and Marketing Budget`: row 1's note runs from A to D on page 1 and on
//! over E and F on page 2).

use super::*;
use crate::build::sheet_print_grid::SheetFrame;
use crate::layout::fake::HalfEm;
use crate::model::TableItem;

fn cell(text: &str) -> GridCell {
    GridCell {
        text: text.to_string(),
        ..GridCell::default()
    }
}

/// Three 200-point columns on a 500-point area (bands A–B and C); A1 holds a long note.
fn tables(note: &str, print: Option<SheetFrame>) -> Vec<(usize, TableItem)> {
    let grid = Grid {
        rows: vec![
            vec![cell(note), cell(""), cell("")],
            vec![cell("x"), cell("y"), cell("z")],
        ],
        column_widths: vec![200.0; 3],
        row_heights: vec![20.0; 2],
        print,
        ..Grid::default()
    };
    let area = Rect {
        x: 10.0,
        y: 20.0,
        width: 500.0,
        height: 700.0,
    };
    grid_items(&grid, area, 0, &HalfEm)
        .into_iter()
        .filter_map(|placed| match placed.item {
            RenderItem::Table(table) => Some((placed.page, table)),
            _ => None,
        })
        .collect()
}

fn first_text(table: &TableItem) -> String {
    table.cells[0].lines[0]
        .segments
        .iter()
        .map(|s| s.text.as_str())
        .collect()
}

#[test]
fn spilling_text_is_clipped_at_the_band_end_and_continues_on_the_next_page() {
    let note = "n".repeat(100); // 100 × 4.5 = 450 points: over B, into C
    let pages = tables(&note, Some(SheetFrame::default()));
    let (_, first) = &pages[0];
    assert_eq!((first.clips[0].x, first.clips[0].width), (10.0, 400.0));
    let (page, next) = &pages[1];
    assert_eq!(*page, 1);
    assert_eq!(first_text(next), note, "the note goes on over C");
    assert_eq!((next.clips[0].x, next.clips[0].width), (10.0, 200.0));
    assert!((next.cells[0].lines[0].segments[0].x - (10.0 - 400.0 + 3.0)).abs() < 0.01);
}

#[test]
fn a_note_that_ends_inside_its_band_is_not_repeated() {
    let pages = tables(&"n".repeat(50), Some(SheetFrame::default()));
    assert_eq!(first_text(&pages[1].1), "z");
}

#[test]
fn an_unprinted_table_keeps_its_spill_to_the_content_edge() {
    let pages = tables(&"n".repeat(100), None);
    let (_, first) = &pages[0];
    assert_eq!(first.clips[0].width, 500.0);
}
