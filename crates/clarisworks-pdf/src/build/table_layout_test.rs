use super::*;
use crate::layout::fake::HalfEm;
use crate::model::{ShapeGeometry, ShapeItem};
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
