//! The row and column headings AppleWorks prints around a spreadsheet page (when the
//! document shows them): a grey band of column letters above the cells, a grey band of row
//! numbers left of them, a line between headings, and a frame around the printed area.
//! Emulator prints: grey 0.8 bands, bold 9 pt labels centred in their cell, the column band
//! as high and the row band as wide as the document stores. Each heading cell is a raised
//! button (`Launch Schedule`'s PostScript): 1-point white top and left edges, 0.533 grey
//! bottom and right edges, 1-point black lines between the cells; the frame is a hairline.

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
const WHITE: Rgb = Rgb {
    red: 255,
    green: 255,
    blue: 255,
};
const SHADOW: Rgb = Rgb {
    red: 136,
    green: 136,
    blue: 136,
};
/// The separators' pen and the frame's hairline, in points.
const SEPARATOR: f32 = 1.0;
const HAIRLINE: f32 = 1.0 / 64.0;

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
        if w > 0.0 {
            items.extend(bevel(x0, y0, w, h));
        }
        let mut x = x0 + w;
        for (column, width) in page.columns {
            let name = u32::try_from(*column).map_or_else(|_| String::new(), column_name);
            items.extend(bevel(x, y0, *width, h));
            labels.push(label(name, (x, y0, *width, h), measure));
            lines.push(line((x, y0), (x, y0 + h), BLACK, SEPARATOR));
            x += width;
        }
        lines.push(line(
            (x0, y0 + h),
            (x0 + w + cells_width, y0 + h),
            BLACK,
            SEPARATOR,
        ));
    }
    if w > 0.0 {
        items.push(fill_item(x0, y0 + h, w, cells_height, HEADING_GREY));
        let mut y = y0 + h;
        for (row, height) in page.rows {
            items.extend(bevel(x0, y, w, *height));
            labels.push(label((row + 1).to_string(), (x0, y, w, *height), measure));
            lines.push(line((x0, y), (x0 + w, y), BLACK, SEPARATOR));
            y += height;
        }
        let band = (x0 + w, y0 + h);
        lines.push(line(band, (band.0, band.1 + cells_height), BLACK, SEPARATOR));
    }
    let (right, bottom) = (x0 + w + cells_width, y0 + h + cells_height);
    lines.extend([
        line((x0, y0), (right, y0), BLACK, HAIRLINE),
        line((right, y0), (right, bottom), BLACK, HAIRLINE),
        line((right, bottom), (x0, bottom), BLACK, HAIRLINE),
        line((x0, bottom), (x0, y0), BLACK, HAIRLINE),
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

/// The raised edges of a heading cell: white top and left, grey bottom and right, each a
/// 1-point line just inside the cell.
fn bevel(x: f32, y: f32, width: f32, height: f32) -> [RenderItem; 4] {
    let (right, bottom) = (x + width, y + height);
    [
        line((x + 1.0, y + 0.5), (right, y + 0.5), WHITE, SEPARATOR),
        line((x + 1.5, y), (x + 1.5, bottom - 1.0), WHITE, SEPARATOR),
        line((x + 2.0, bottom - 1.5), (right, bottom - 1.5), SHADOW, SEPARATOR),
        line(
            (right - 0.5, y + 1.0),
            (right - 0.5, bottom - 1.0),
            SHADOW,
            SEPARATOR,
        ),
    ]
}

fn line(from: (f32, f32), to: (f32, f32), colour: Rgb, width: f32) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Line { from, to },
        fill: None,
        stroke: Some(colour),
        stroke_width: width,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}
