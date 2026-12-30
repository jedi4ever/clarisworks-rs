use super::*;
use crate::layout::fake::HalfEm;
use crate::model::{ShapeGeometry, ShapeItem, TableItem};
use crate::style::Rgb;

const RED: Rgb = Rgb {
    red: 0xdd,
    green: 0,
    blue: 0,
};

fn cell(text: &str, fill: Option<Rgb>) -> GridCell {
    GridCell {
        text: text.to_string(),
        fill,
        ..GridCell::default()
    }
}

fn area() -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: 500.0,
        height: 700.0,
    }
}

#[test]
fn fills_take_the_stored_row_height_and_hidden_rows_draw_nothing() {
    let grid = Grid {
        rows: vec![
            vec![cell("a", None), cell("", Some(RED))],
            vec![cell("b", Some(RED)), cell("c", None)],
            vec![cell("hidden", Some(RED)), cell("", None)],
        ],
        header_rows: 0,
        column_widths: vec![72.0, 40.0],
        row_heights: vec![14.0, 30.0, 0.0],
        print: None,
        page_breaks: Vec::new(),
    };
    let items = grid_items(&grid, area(), 0, &HalfEm);
    let fills: Vec<Rect> = items
        .iter()
        .filter_map(|placed| match &placed.item {
            RenderItem::Shape(ShapeItem {
                geometry: ShapeGeometry::Rectangle(rect),
                ..
            }) => Some(*rect),
            _ => None,
        })
        .collect();
    let expected = [(72.0, 0.0, 40.0, 14.0), (0.0, 14.0, 72.0, 30.0)];
    assert_eq!(fills.len(), expected.len(), "the hidden row's fill is left out");
    for (rect, (x, y, width, height)) in fills.iter().zip(expected) {
        assert_eq!((rect.x, rect.y, rect.width, rect.height), (x, y, width, height));
    }
    let Some(RenderItem::Table(table)) = items.last().map(|placed| &placed.item) else {
        panic!("the table comes after its fills")
    };
    assert_eq!(table.row_heights, vec![14.0, 30.0]);
}

fn table_of(grid: &Grid) -> TableItem {
    let items = grid_items(grid, area(), 0, &HalfEm);
    match items.last().map(|placed| &placed.item) {
        Some(RenderItem::Table(table)) => table.clone(),
        _ => panic!("a table"),
    }
}

fn long(wrap: bool) -> GridCell {
    GridCell {
        text: "a long sentence here".into(),
        wrap,
        ..GridCell::default()
    }
}

#[test]
fn text_that_does_not_wrap_stays_on_one_line_clipped_by_its_cell() {
    let grid = Grid {
        rows: vec![vec![long(false), cell("x", None)]],
        column_widths: vec![40.0, 40.0],
        row_heights: vec![14.0],
        ..Grid::default()
    };
    let table = table_of(&grid);
    assert_eq!(table.cells[0].lines.len(), 1);
    assert_eq!(
        table.clips[0],
        Rect {
            x: 0.0,
            y: 0.0,
            width: 40.0,
            height: 14.0
        }
    );
    assert_eq!(table.clips.len(), table.cells.len());
}

#[test]
fn wrapping_text_breaks_in_its_column_and_keeps_its_stored_row() {
    let grid = Grid {
        rows: vec![vec![long(true), GridCell::default()]],
        column_widths: vec![40.0, 40.0],
        row_heights: vec![14.0],
        ..Grid::default()
    };
    let table = table_of(&grid);
    assert!(table.cells[0].lines.len() > 1, "broken into lines");
    assert_eq!(table.clips[0].width, 40.0, "a wrapping cell does not spill");
    assert_eq!(table.row_heights, vec![14.0]);
}

#[test]
fn rows_without_a_stored_height_grow_to_fit_wrapped_text() {
    let flat = table_of(&Grid {
        rows: vec![vec![long(false)]],
        column_widths: vec![40.0],
        ..Grid::default()
    });
    let grown = table_of(&Grid {
        rows: vec![vec![long(true)]],
        column_widths: vec![40.0],
        ..Grid::default()
    });
    assert!(grown.row_heights[0] > 2.0 * flat.row_heights[0], "{grown:?}");
}

#[test]
fn right_aligned_text_runs_left_over_empty_cells_and_borders_are_drawn() {
    let label = GridCell {
        text: "a long label:".into(),
        align: clarisworks::CellAlignment::Right,
        borders: clarisworks::BORDER_BOTTOM,
        ..GridCell::default()
    };
    let grid = Grid {
        rows: vec![vec![GridCell::default(), label]],
        column_widths: vec![60.0, 30.0],
        row_heights: vec![14.0],
        ..Grid::default()
    };
    let items = grid_items(&grid, area(), 0, &HalfEm);
    let table = table_of(&grid);
    assert_eq!((table.clips[0].x, table.clips[0].width), (0.0, 90.0));
    let bottom = items.iter().any(|placed| {
        matches!(&placed.item, RenderItem::Shape(ShapeItem { geometry: ShapeGeometry::Line { from, to }, .. })
            if *from == (60.0, 14.0) && *to == (90.0, 14.0))
    });
    assert!(bottom, "the bottom border of the second cell");
}
