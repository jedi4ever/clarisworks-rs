//! Spreadsheet cell fills: the fill colour of each cell's graphic style
//! (`Document::cell_fill`), drawn under the table grid.

use super::table_grid::GridCell;
use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::{Document, Spreadsheet};

/// Sets the fill of every styled cell, growing the rows for cells that hold only a fill.
pub fn add_fills(doc: &Document, sheet: &Spreadsheet, rows: &mut Vec<Vec<GridCell>>) {
    const WHITE: clarisworks::Rgb = clarisworks::Rgb {
        r: 0xff,
        g: 0xff,
        b: 0xff,
    };
    for cell in &sheet.cells {
        let Some(fill) = cell.style.and_then(|style| doc.cell_fill(style)) else {
            continue;
        };
        let (Ok(row), Ok(column)) = (usize::try_from(cell.row), usize::try_from(cell.column)) else {
            continue;
        };
        if fill == WHITE || row > usize::from(sheet.max_row) || column > usize::from(sheet.max_column) {
            continue;
        }
        if rows.len() <= row {
            rows.resize(row + 1, Vec::new());
        }
        if rows[row].len() <= column {
            rows[row].resize(column + 1, GridCell::default());
        }
        rows[row][column].fill = Some(Rgb {
            red: fill.r,
            green: fill.g,
            blue: fill.b,
        });
    }
}

/// A cell's background, painted before the grid and the text.
pub fn fill_item(x: f32, y: f32, width: f32, height: f32, fill: Rgb) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(Rect { x, y, width, height }),
        fill: Some(fill),
        stroke: None,
        stroke_width: 0.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}
