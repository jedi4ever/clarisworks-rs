//! Printed spreadsheet text spilling across a page's column band. AppleWorks draws spilling
//! text once per empty cell it covers, each copy clipped to that cell (emulator prints), so
//! the text stops at the band's last column on its page and goes on over the next band's
//! first columns on the following page (public `Sales and Marketing Budget`, rows 1–14).

use super::table_cell_text::PADDING;
use super::table_cells::{spills, text_width};
use super::table_grid::GridCell;
use crate::layout::TextMeasure;
use std::ops::Range;

/// Text from a cell left of a band that shows in the band's first columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Carried {
    /// The cell the text belongs to.
    pub column: usize,
    /// Points from that cell's left edge to the band's start.
    pub back: f32,
    /// The width the text covers inside the band (empty cells from the band's start).
    pub shown: f32,
}

/// The text of `row` that spills into `band` from a cell left of it, if any reaches it.
#[must_use]
pub fn carried_into(
    row: &[GridCell],
    band: &Range<usize>,
    widths: &[f32],
    measure: &dyn TextMeasure,
) -> Option<Carried> {
    let empty = |c: &usize| row.get(*c).is_some_and(|cell| cell.text.is_empty());
    if band.start == 0 || !empty(&band.start) {
        return None;
    }
    let column = (0..band.start).rev().find(|c| !empty(c))?;
    if !spills(row, column) {
        return None;
    }
    let back: f32 = widths[column..band.start].iter().sum();
    let reach = PADDING + text_width(&row[column], measure);
    let run_end = (band.start..band.end).find(|c| !empty(c)).unwrap_or(band.end);
    let shown: f32 = widths[band.start..run_end].iter().sum();
    (reach > back).then_some(Carried { column, back, shown })
}
