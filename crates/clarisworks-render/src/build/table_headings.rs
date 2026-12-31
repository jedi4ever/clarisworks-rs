//! The row and column headings AppleWorks prints around a spreadsheet page (when the
//! document shows them), drawn as its PostScript draws them (ADR 0062, ADR 0070; public
//! `Cashflow Statement`, `Launch Schedule`, `Gradebook`). From the text area's corner `o`,
//! the column band starts a point lower and the row band two points further right; grey 0.8
//! bands, each heading cell a raised button: 1-point white lines along its inside top and
//! left edges, 0.533 grey along its bottom and right, a 1-point black line on its far side
//! (QuickDraw's pen hangs right of and below the cell edge). After the labels black lines
//! run along the bands' outer top and left edges, and a hairline frames the printed area.
//! The cells start a point further in than our grid's origin; their text and borders keep
//! their places (both already match the print).

use self::labels::heading_label;
use super::sheet_print_grid::SheetFrame;
use super::table_fills::fill_item;
use crate::model::{RenderItem, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::column_name;

#[path = "heading_labels.rs"]
mod labels;

#[cfg(test)]
#[path = "table_headings_test.rs"]
mod tests;

const GREY: Rgb = Rgb {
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
/// The heading lines' pen and the frame's hairline, in points.
const PEN: f32 = 1.0;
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
pub fn heading_items(frame: &SheetFrame, page: &PageCells) -> Vec<RenderItem> {
    let (w, h) = (frame.heading_width, frame.heading_height);
    if w <= 0.0 && h <= 0.0 {
        return Vec::new();
    }
    let (ox, oy) = page.origin;
    let cells_w: f32 = page.columns.iter().map(|(_, width)| width).sum();
    let rows_h: f32 = page.rows.iter().map(|(_, height)| height).sum();
    let mut items = Vec::new();
    if h > 0.0 {
        if w > 0.0 {
            items.push(fill_item(ox + 2.0, oy + 1.0, w - 1.0, h, GREY));
            items.extend(bevel((ox + 1.0, oy + 1.0), (ox + w, oy + h)));
            items.push(fill_item(ox + w, oy + 1.0, 1.0, h, GREY));
            items.push(vline(ox + w + 0.5, oy + 1.0, oy + 1.0 + h, BLACK));
            items.push(vline(ox + w + 0.5, oy + h, oy + h + 1.0, BLACK));
        }
        items.push(fill_item(ox + w, oy + 1.0, cells_w + 1.0, h, GREY));
        items.push(hline(ox + w, ox + w + cells_w + 1.0, oy + h + 0.5, BLACK));
        let mut left = ox + w + 1.0;
        for (column, width) in page.columns {
            let name = column_name(u32::try_from(*column).unwrap_or(u32::MAX));
            items.extend(bevel((left, oy + 1.0), (left + width - 1.0, oy + h)));
            items.push(heading_label(name, left, *width, oy + h + 1.0));
            items.push(vline(left + width - 0.5, oy + 1.0, oy + 1.0 + h, BLACK));
            left += width;
        }
        items.push(hline(ox + 1.0, ox + w + cells_w + 2.0, oy + 1.5, BLACK));
    }
    if w > 0.0 {
        // AppleWorks draws the line under the corner both before and after the band's fill.
        let under_corner = [
            hline(ox + 2.0, ox + w + 1.0, oy + h + 0.5, BLACK),
            vline(ox + w + 0.5, oy + h, oy + h + 1.0, BLACK),
        ];
        if h > 0.0 {
            items.push(fill_item(ox + 2.0, oy + h, w - 1.0, 1.0, GREY));
            items.extend(under_corner.clone());
        }
        items.push(fill_item(ox + 2.0, oy + h, w - 1.0, rows_h + 1.0, GREY));
        if h > 0.0 {
            items.push(under_corner[0].clone());
        }
        items.push(vline(ox + w + 0.5, oy + h, oy + h + rows_h, BLACK));
        let mut top = oy + h + 1.0;
        for (row, height) in page.rows {
            items.extend(bevel((ox + 2.0, top), (ox + w, top + height - 1.0)));
            items.push(heading_label(
                (row + 1).to_string(),
                ox + 2.0,
                w - 1.0,
                top + height,
            ));
            items.push(hline(ox + 2.0, ox + w + 1.0, top + height - 0.5, BLACK));
            top += height;
        }
        items.push(vline(ox + 1.5, oy + 1.0, oy + h + rows_h + 2.0, BLACK));
    }
    let (left, top) = (ox + 0.5, oy + 0.5);
    let (right, bottom) = (left + w + cells_w, top + h + rows_h);
    items.extend([
        hairline((left, top), (right, top)),
        hairline((right, top), (right, bottom)),
        hairline((right, bottom), (left, bottom)),
        hairline((left, bottom), (left, top)),
    ]);
    items
}

/// The raised edges of the heading cell whose inside runs from `(left, top)` to `(right,
/// bottom)`: 1-point lines, white along the top and left, grey along the bottom and right.
fn bevel((left, top): (f32, f32), (right, bottom): (f32, f32)) -> [RenderItem; 4] {
    [
        hline(left, right, top + 0.5, WHITE),
        vline(left + 0.5, top, bottom, WHITE),
        hline(left + 1.0, right, bottom - 0.5, SHADOW),
        vline(right - 0.5, top + 1.0, bottom, SHADOW),
    ]
}

fn hline(from: f32, to: f32, y: f32, colour: Rgb) -> RenderItem {
    line((from, y), (to, y), colour, PEN)
}

fn vline(x: f32, from: f32, to: f32, colour: Rgb) -> RenderItem {
    line((x, from), (x, to), colour, PEN)
}

fn hairline(from: (f32, f32), to: (f32, f32)) -> RenderItem {
    line(from, to, BLACK, HAIRLINE)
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
