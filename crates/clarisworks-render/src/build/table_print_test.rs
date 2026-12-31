//! A spreadsheet printed with its saved settings: headings, page order, grid, baselines.

use super::*;
use crate::build::sheet_print_grid::SheetFrame;
use crate::layout::fake::HalfEm;
use crate::model::{ShapeGeometry, TextBlock};

fn cell(text: &str) -> GridCell {
    GridCell {
        text: text.to_string(),
        ..GridCell::default()
    }
}

/// Three columns of 200 points and three rows of 300 on a 500 × 700 area: two bands, two
/// row chunks.
fn printed(frame: SheetFrame) -> Vec<PlacedItem> {
    let grid = Grid {
        rows: (0..3)
            .map(|r| (0..3).map(|c| cell(&format!("r{r}c{c}"))).collect())
            .collect(),
        column_widths: vec![200.0; 3],
        row_heights: vec![300.0; 3],
        print: Some(frame),
        ..Grid::default()
    };
    let area = Rect {
        x: 10.0,
        y: 20.0,
        width: 500.0,
        height: 700.0,
    };
    grid_items(&grid, area, 0, &HalfEm)
}

fn page_texts(items: &[PlacedItem], page: usize) -> Vec<String> {
    let texts = |block: &TextBlock| -> Vec<String> {
        block
            .lines
            .iter()
            .flat_map(|l| l.segments.iter().map(|s| s.text.clone()))
            .collect()
    };
    items
        .iter()
        .filter(|placed| placed.page == page)
        .flat_map(|placed| match &placed.item {
            RenderItem::Table(table) => table.cells.iter().flat_map(texts).collect(),
            RenderItem::TextBlock(block) => texts(block),
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn pages_go_across_first_and_the_grid_follows_the_setting() {
    let items = printed(SheetFrame::default());
    assert_eq!(page_texts(&items, 0), ["r0c0", "r0c1", "r1c0", "r1c1"]);
    assert_eq!(page_texts(&items, 1), ["r0c2", "r1c2"], "next columns, same rows");
    assert_eq!(page_texts(&items, 2), ["r2c0", "r2c1"]);
    let grids: Vec<bool> = items
        .iter()
        .filter_map(|placed| match &placed.item {
            RenderItem::Table(table) => Some(table.grid),
            _ => None,
        })
        .collect();
    assert_eq!(grids, [false; 4]);
}

#[test]
fn headings_label_the_printed_columns_and_rows_and_move_the_cells() {
    let frame = SheetFrame {
        first_row: 14,
        first_column: 1,
        heading_height: 14.0,
        heading_width: 30.0,
        cell_grid: true,
    };
    let items = printed(frame);
    // 500 - 30 leaves room for two columns, 700 - 14 for two rows.
    assert_eq!(
        page_texts(&items, 0),
        ["B", "C", "15", "16", "r0c0", "r0c1", "r1c0", "r1c1"]
    );
    assert_eq!(page_texts(&items, 1)[..3], ["D", "15", "16"]);
    let table = items
        .iter()
        .find_map(|placed| match &placed.item {
            RenderItem::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    assert!(table.grid);
    assert_eq!((table.rect.x, table.rect.y), (40.0, 34.0));
    let lines = |black: bool| {
        items
            .iter()
            .filter(|placed| placed.page == 0)
            .filter(|placed| match &placed.item {
                RenderItem::Shape(shape) => {
                    matches!(shape.geometry, ShapeGeometry::Line { .. })
                        && (shape.stroke.is_some_and(|c| c.red == 0 && c.green == 0) == black)
                }
                _ => false,
            })
            .count()
    };
    assert_eq!(
        lines(true),
        2 + 1 + 2 + 1 + 3 + 1 + 2 + 1 + 4,
        "corner side and tick, column band bottom, column separators, band top edge, row band \
         top (before and after its fill) and tick, row band side, row separators, band left \
         edge, frame"
    );
    // AppleWorks's raised heading cells: a white top and left edge, a grey bottom and right
    // edge, on the corner, both columns and both rows.
    assert_eq!(lines(false), 4 * 5, "bevels");
}

#[test]
fn printed_text_sits_on_the_row_bottom_minus_the_descent() {
    let items = printed(SheetFrame::default());
    let Some(RenderItem::Table(table)) = items
        .iter()
        .map(|placed| &placed.item)
        .find(|item| matches!(item, RenderItem::Table(_)))
    else {
        panic!("a table");
    };
    // HalfEm: 9 pt cell text, descent 0.2 × 9.
    let baseline = table.cells[0].lines[0].baseline;
    assert!((baseline - (20.0 + 300.0 - 1.8)).abs() < 0.01, "{baseline}");
}

#[test]
fn a_row_ending_one_point_above_the_bottom_still_fits() {
    // JIAN Invoice: its 42nd row ends 719 points below the 720-point text area's top
    // (14-point headings included) and AppleWorks prints it on page 1.
    let grid = Grid {
        rows: vec![vec![cell("a")], vec![cell("b")]],
        column_widths: vec![100.0],
        row_heights: vec![349.0, 350.0],
        print: Some(SheetFrame::default()),
        ..Grid::default()
    };
    let area = Rect {
        x: 0.0,
        y: 0.0,
        width: 500.0,
        height: 700.0,
    };
    let items = grid_items(&grid, area, 0, &HalfEm);
    assert_eq!(page_texts(&items, 0), ["a", "b"]);
}
