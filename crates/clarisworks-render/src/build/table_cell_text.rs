//! A table cell's text block and the rectangle it is clipped to.
//!
//! A cell whose format wraps breaks its text into lines inside its column (all lines are
//! laid out; the clip shows those inside the row). Other cells keep their text on one
//! line: text longer than the cell is not broken but clipped, anchored at the side its
//! alignment names, the way a spreadsheet cuts it off. A printed spreadsheet puts that line
//! on the row's bottom (`bottom_aligned`): AppleWorks's baseline is the row's bottom edge
//! minus the font's descent (emulator prints: Times 12 three points, Helvetica 10 two points
//! above the line).

use super::table_cells::{cell_paragraph, grid_cell_style, text_width};
use super::table_grid::GridCell;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, TextBlock};
use crate::style::Alignment;

/// Space between the cell border and its text.
pub const PADDING: f32 = 3.0;
/// Height given to wrapped text before clipping (far more lines than any row shows).
const UNBOUNDED: f32 = 10_000.0;

/// Where one cell sits: its left edge, top, the width its text may use (`room`, wider than
/// the column when it spills), the row's height and the row's line height; whether its
/// one-line text sits on the row's bottom.
pub struct CellPlace {
    pub x: f32,
    pub top: f32,
    pub room: f32,
    pub row_height: f32,
    pub line: f32,
    pub bottom_aligned: bool,
}

/// The cell's laid-out text and its clip rectangle (`room` wide, the row tall).
pub fn cell_block(cell: &GridCell, place: &CellPlace, measure: &dyn TextMeasure) -> (TextBlock, Rect) {
    let CellPlace {
        x,
        top,
        room,
        row_height,
        line,
        bottom_aligned,
    } = *place;
    // Stored rows can be lower than the text with padding: the text keeps its line.
    let pad = PADDING.min(((row_height - line) / 2.0).max(0.0));
    let paragraph = cell_paragraph(cell);
    let inner = room - 2.0 * PADDING;
    let plain_height = (row_height - 2.0 * pad).max(line);
    let mut rect = Rect {
        x: x + PADDING,
        y: top + pad,
        width: inner,
        // Every line laid out, none dropped: the clip below cuts the text to the row (an
        // underlined, outlined or shadowed face makes a line deeper than the row's plain one).
        height: UNBOUNDED,
    };
    if !cell.wrap {
        let single = text_width(cell, measure) + 1.0;
        if single > inner {
            rect.width = single;
            match paragraph.format.alignment {
                Alignment::Right => rect.x = x + room - PADDING - single,
                Alignment::Center => rect.x = x + (room - single) / 2.0,
                _ => {}
            }
        }
    }
    let clip = Rect {
        x,
        y: top,
        width: room,
        height: row_height,
    };
    let mut block = lay_out_block(rect, &[paragraph], measure);
    if !cell.wrap {
        block.rect.height = plain_height;
    }
    if bottom_aligned && !cell.wrap {
        let descent = measure.metrics(&grid_cell_style(cell)).descent;
        if let Some(first) = block.lines.first() {
            let shift = top + row_height - descent - first.baseline;
            block.rect.y += shift;
            for line in &mut block.lines {
                line.baseline += shift;
            }
        }
    }
    (block, clip)
}

/// Height a wrapping cell needs in a column `width` wide (its lines plus padding); 0 for a
/// cell that does not wrap.
pub fn wrapped_height(cell: &GridCell, width: f32, line: f32, measure: &dyn TextMeasure) -> f32 {
    if !cell.wrap || cell.text.is_empty() {
        return 0.0;
    }
    let place = CellPlace {
        x: 0.0,
        top: 0.0,
        room: width,
        row_height: line + 2.0 * PADDING,
        line,
        bottom_aligned: false,
    };
    let (block, _) = cell_block(cell, &place, measure);
    #[allow(clippy::cast_precision_loss)] // a handful of lines
    let lines = block.lines.len().max(1) as f32;
    lines * line + 2.0 * PADDING
}
