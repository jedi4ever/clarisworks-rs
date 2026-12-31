//! A spreadsheet laid out the way AppleWorks prints it, from the print settings saved in the
//! file (`Spreadsheet::print`, generations 4–5): the print range (else the cells from A1 to
//! the cell table's last row and column, within the document size), empty rows and columns
//! included, with row and column headings and the cell grid only when the document shows them.

use super::table_fills::add_fills;
use super::table_grid::{main_table_grid, sheet_rows, Grid, GridCell};
use clarisworks::{Document, DocumentKind, Encoding, Spreadsheet};

/// Column heading height and row heading width AppleWorks uses when none is stored.
pub(super) const HEADING_HEIGHT: f32 = 14.0;
pub(super) const HEADING_WIDTH: f32 = 30.0;
/// Largest number of cells laid out from print settings; bigger ranges keep the plain table.
const MAX_CELLS: usize = 1 << 20;

/// What a printed spreadsheet page shows besides its cells.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetFrame {
    /// Sheet row of the grid's first row (zero-based, for the row numbers).
    pub first_row: usize,
    /// Sheet column of the grid's first column (for the column letters).
    pub first_column: usize,
    /// Height of the column heading row; 0 when column headings are not printed.
    pub heading_height: f32,
    /// Width of the row heading column; 0 when row numbers are not printed.
    pub heading_width: f32,
    /// Draw the cell grid.
    pub cell_grid: bool,
}

/// The grid the document's own table prints: a spreadsheet's saved print range and options
/// when the file has them (`sheet_print_grid`), else [`main_table_grid`].
#[must_use]
pub fn printed_table_grid(doc: &Document, encoding: Encoding, objects: Option<(f32, f32)>) -> Option<Grid> {
    let printed = (doc.header.kind == DocumentKind::Spreadsheet)
        .then(|| doc.main_spreadsheet())
        .flatten()
        .and_then(|sheet| print_grid(doc, sheet, encoding, objects));
    printed.or_else(|| main_table_grid(doc, encoding))
}

/// The printed range of `sheet` as a grid; `None` without print settings. Without a saved
/// range it reaches as far right and down as the drawn objects (`objects`: points from A1).
#[must_use]
pub fn print_grid(
    doc: &Document,
    sheet: &Spreadsheet,
    encoding: Encoding,
    objects: Option<(f32, f32)>,
) -> Option<Grid> {
    let print = sheet.print?;
    let (top, left, bottom, right) = if let Some(range) = print.range {
        (range.top, range.left, range.bottom, range.right)
    } else {
        let (x, y) = objects.unwrap_or_default();
        let width = |c: u16| sheet.column_width(u32::from(c));
        let height = |r: u16| row_height(sheet, print.default_row_height, usize::from(r));
        let (last_row, last_column) = last_stored_cell(sheet);
        let right = reach(last_column, print.columns.min(256), &width, x);
        (0, 0, reach(last_row, print.rows, &height, y), right)
    };
    // A zero document size is not a limit.
    let last = |size: u16| size.checked_sub(1).unwrap_or(u16::MAX);
    let bottom = usize::from(bottom.min(last(print.rows)));
    let right = usize::from(right.min(last(print.columns)).min(255));
    let (top, left) = (usize::from(top).min(bottom), usize::from(left).min(right));
    if (bottom - top + 1) * (right - left + 1) > MAX_CELLS {
        return None;
    }
    let mut rows = sheet_rows(doc, sheet, encoding);
    add_fills(doc, sheet, &mut rows);
    rows.resize(bottom + 1, Vec::new());
    let rows: Vec<Vec<GridCell>> = rows
        .drain(top..)
        .map(|mut row| {
            row.resize(right + 1, GridCell::default());
            row.drain(left..).collect()
        })
        .collect();
    let index = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
    let heading = |shown: bool, stored: u16, default: f32| match (shown, stored) {
        (false, _) => 0.0,
        (true, 0) => default,
        (true, stored) => f32::from(stored),
    };
    Some(Grid {
        rows,
        header_rows: 0,
        column_widths: (left..=right).map(|c| sheet.column_width(index(c))).collect(),
        row_heights: (top..=bottom)
            .map(|r| row_height(sheet, print.default_row_height, r))
            .collect(),
        print: Some(SheetFrame {
            first_row: top,
            first_column: left,
            heading_height: heading(print.column_headings, print.heading_height, HEADING_HEIGHT),
            heading_width: heading(print.row_headings, print.heading_width, HEADING_WIDTH),
            cell_grid: print.grid,
        }),
        page_breaks: sheet
            .row_breaks
            .iter()
            .filter_map(|row| usize::from(*row).checked_sub(top))
            .collect(),
    })
}

/// A row's listed height, else the document's default row height (14 when not stored).
pub(super) fn row_height(sheet: &Spreadsheet, default: u16, row: usize) -> f32 {
    let row = u32::try_from(row).unwrap_or(u32::MAX);
    match sheet.row_heights.iter().find(|(r, _)| *r == row) {
        Some((_, height)) => f32::from(*height),
        None if default > 0 => f32::from(default),
        None => sheet.row_height(row),
    }
}

/// The last row and column holding a stored cell (blank formatted cells count), within the
/// cell table's recorded extent: AppleWorks prints to there, not to the extent (public
/// `Fin Ratio Analysis` records row 128 and prints to its last cell, row 66).
fn last_stored_cell(sheet: &Spreadsheet) -> (u16, u16) {
    let last = |of: fn(&clarisworks::Cell) -> u32, recorded: u16| {
        let stored = sheet.cells.iter().map(of).max().unwrap_or(0);
        u16::try_from(stored).unwrap_or(u16::MAX).min(recorded)
    };
    (
        last(|c| c.row, sheet.max_row),
        last(|c| c.column, sheet.max_column),
    )
}

/// The last index from `end` on whose cumulative size (`size`, from 0) reaches `to`, below
/// `limit`.
fn reach(end: u16, limit: u16, size: &dyn Fn(u16) -> f32, to: f32) -> u16 {
    let mut used: f32 = (0..=end).map(size).sum();
    let mut last = end;
    while used < to - 0.5 && last + 1 < limit {
        last += 1;
        used += size(last);
    }
    last
}
