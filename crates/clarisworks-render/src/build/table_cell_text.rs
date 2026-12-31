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
/// Space between right-aligned text and the cell's right edge: AppleWorks ends it 2 points
/// inside (QuickDraw's right edge is exclusive; emulator prints, ADR 0075).
const RIGHT_PADDING: f32 = 2.0;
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
    let right_aligned = paragraph.format.alignment == Alignment::Right;
    let inner = room - PADDING - if right_aligned { RIGHT_PADDING } else { PADDING };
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
                Alignment::Right => rect.x = x + room - RIGHT_PADDING - single,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use clarisworks::CellAlignment;

    fn text_end(align: CellAlignment) -> (f32, f32) {
        let cell = GridCell {
            text: "18040".to_string(),
            align,
            ..GridCell::default()
        };
        let place = CellPlace {
            x: 342.0,
            top: 0.0,
            room: 82.0,
            row_height: 17.0,
            line: 12.0,
            bottom_aligned: true,
        };
        let (block, _) = cell_block(&cell, &place, &HalfEm);
        let first = block.lines[0].segments.first().expect("text").x;
        let last = block.lines[0].segments.last().expect("text");
        (first, last.x + last.width)
    }

    /// Public `Sales and Marketing Budget`: `397 399 :M (18040)S` in the cell 342–424, five
    /// Times 10 digits 25 points wide, so the number ends 2 points left of the cell's right
    /// edge; left-aligned text starts 3 points right of its left edge (`41 398 :M` at 38).
    #[test]
    fn right_aligned_text_ends_two_points_inside_the_cell() {
        assert!((text_end(CellAlignment::Right).1 - 422.0).abs() < 0.01);
        assert!((text_end(CellAlignment::Left).0 - 345.0).abs() < 0.01);
    }
}
