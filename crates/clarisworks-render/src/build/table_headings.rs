//! The row and column headings AppleWorks prints around a spreadsheet page (when the
//! document shows them): a grey band of column letters above the cells, a grey band of row
//! numbers left of them, a line between headings, and a frame around the printed area.
//! Emulator prints: grey 0.8 bands, bold 9 pt labels centred in their cell, the column band
//! as high and the row band as wide as the document stores.

use super::sheet_print_grid::SheetFrame;
use super::table_cell_text::{cell_block, CellPlace};
use super::table_fills::fill_item;
use super::table_grid::GridCell;
use crate::layout::TextMeasure;
use crate::model::{RenderItem, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::{column_name, CellAlignment};

const HEADING_GREY: Rgb = Rgb {
    red: 204,
    green: 204,
    blue: 204,
};
const BLACK: Rgb = Rgb {
    red: 0,
    green: 0,
    blue: 0,
};

/// One printed page's columns (sheet column index, width) and rows (sheet row, height),
/// and the top-left corner of the headings.
pub struct PageCells<'a> {
    pub columns: &'a [(usize, f32)],
    pub rows: &'a [(usize, f32)],
    pub origin: (f32, f32),
}

/// The heading bands, labels, lines and frame of one page.
#[must_use]
pub fn heading_items(frame: &SheetFrame, page: &PageCells, measure: &dyn TextMeasure) -> Vec<RenderItem> {
    let (w, h) = (frame.heading_width, frame.heading_height);
    if w <= 0.0 && h <= 0.0 {
        return Vec::new();
    }
    let (x0, y0) = page.origin;
    let cells_width: f32 = page.columns.iter().map(|(_, width)| width).sum();
    let cells_height: f32 = page.rows.iter().map(|(_, height)| height).sum();
    let mut items = Vec::new();
    let mut labels = Vec::new();
    let mut lines = Vec::new();
    if h > 0.0 {
        items.push(fill_item(x0, y0, w + cells_width, h, HEADING_GREY));
        let mut x = x0 + w;
        for (column, width) in page.columns {
            let name = u32::try_from(*column).map_or_else(|_| String::new(), column_name);
            labels.push(label(name, (x, y0, *width, h), measure));
            lines.push(line((x, y0), (x, y0 + h)));
            x += width;
        }
        lines.push(line((x0, y0 + h), (x0 + w + cells_width, y0 + h)));
    }
    if w > 0.0 {
        items.push(fill_item(x0, y0 + h, w, cells_height, HEADING_GREY));
        let mut y = y0 + h;
        for (row, height) in page.rows {
            labels.push(label((row + 1).to_string(), (x0, y, w, *height), measure));
            lines.push(line((x0, y), (x0 + w, y)));
            y += height;
        }
        lines.push(line((x0 + w, y0 + h), (x0 + w, y0 + h + cells_height)));
    }
    let (right, bottom) = (x0 + w + cells_width, y0 + h + cells_height);
    lines.extend([
        line((x0, y0), (right, y0)),
        line((right, y0), (right, bottom)),
        line((right, bottom), (x0, bottom)),
        line((x0, bottom), (x0, y0)),
    ]);
    items.extend(lines);
    items.extend(labels);
    items
}

/// A bold label centred in its heading cell, on the cell's text baseline.
fn label(
    text: String,
    (x, top, width, height): (f32, f32, f32, f32),
    measure: &dyn TextMeasure,
) -> RenderItem {
    let cell = GridCell {
        text,
        bold: true,
        align: CellAlignment::Center,
        ..GridCell::default()
    };
    let place = CellPlace {
        x,
        top,
        room: width,
        row_height: height,
        line: height,
        bottom_aligned: true,
    };
    RenderItem::TextBlock(cell_block(&cell, &place, measure).0)
}

fn line(from: (f32, f32), to: (f32, f32)) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Line { from, to },
        fill: None,
        stroke: Some(BLACK),
        stroke_width: 0.5,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}
