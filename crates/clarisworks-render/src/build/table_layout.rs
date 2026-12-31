//! A [`Grid`] laid out as `RenderItem::Table`s, page after page.
//!
//! Spreadsheet columns and rows take their stored widths and heights (hidden rows, height 0,
//! are left out). Other columns are as wide as their widest cell text (plus padding), between
//! [`MIN_COLUMN`] and [`MAX_COLUMN`]; text that spills into empty neighbours does not widen its column, other
//! longer text is clipped by its cell (`table_cell_text`: wrapping cells break into lines,
//! and rows without a stored height grow to fit them). Columns that do not fit the content width continue on
//! later pages (`table_pages`): a spreadsheet printed with its saved settings goes across
//! first, with its headings (`table_headings`); other tables print every band down all its
//! rows before the next band starts. Cell fills are rectangles drawn before the table.

use super::sheet_objects::SheetPage;
use super::table_cell_text::{wrapped_height, PADDING};
use super::table_cells::{cell_style, grid_cell_style, spills, text_width};
use super::table_grid::{Grid, GridCell};
use super::table_headings::{heading_items, PageCells};
use super::table_item::table_item;
use super::table_pages::{column_bands, page_order, row_pages};
use super::PlacedItem;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem};

/// Narrowest and widest column, in points.
pub const MIN_COLUMN: f32 = 24.0;
pub const MAX_COLUMN: f32 = 144.0;
/// Points a printed spreadsheet page keeps free below its last row: AppleWorks starts the
/// cells one point inside the text area and breaks a page before a row that would end past
/// its bottom (emulator prints: `JIAN Invoice`'s page 1 ends 1 point above the bottom,
/// `Home Budget`'s last page holds the 191 points of rows this leaves).
const PRINT_SLACK: f32 = 1.0;

/// Lays `grid` out in `area` from page `first_page` on (the items of [`grid_layout`]).
#[cfg(test)]
#[must_use]
pub fn grid_items(grid: &Grid, area: Rect, first_page: usize, measure: &dyn TextMeasure) -> Vec<PlacedItem> {
    grid_layout(grid, area, first_page, measure).0
}

/// [`grid_items`], and which part of the sheet each page shows ([`SheetPage`]).
#[must_use]
pub fn grid_layout(
    grid: &Grid,
    area: Rect,
    first_page: usize,
    measure: &dyn TextMeasure,
) -> (Vec<PlacedItem>, Vec<SheetPage>) {
    let frame = grid.print.unwrap_or_default();
    // The cells start right of the row headings and below the column headings.
    let cells_area = Rect {
        x: area.x + frame.heading_width,
        y: area.y + frame.heading_height,
        width: area.width - frame.heading_width,
        height: area.height - frame.heading_height,
    };
    let widths = column_widths(grid, cells_area.width, measure);
    let lines: Vec<f32> = grid.rows.iter().map(|row| row_line(row, measure)).collect();
    // Rows without a stored height fit their text, wrapped cells included.
    let fitted = |row: usize| {
        grid.rows[row]
            .iter()
            .zip(&widths)
            .map(|(cell, width)| wrapped_height(cell, *width, lines[row], measure))
            .fold(lines[row] + 2.0 * PADDING, f32::max)
    };
    let heights: Vec<f32> = (0..grid.rows.len())
        .map(|row| grid.row_heights.get(row).copied().unwrap_or_else(|| fitted(row)))
        .collect();
    let header = grid.header_rows.min(grid.rows.len());
    let body_rows: Vec<usize> = (header..grid.rows.len())
        .filter(|row| heights[*row] > 0.0)
        .collect();
    let header_height: f32 = heights[..header].iter().sum();
    let printed = grid.print.is_some();
    let slack = if printed { PRINT_SLACK } else { 0.0 };
    let bands = column_bands(&widths, cells_area.width);
    let chunks = row_pages(
        &body_rows,
        &heights,
        cells_area.height - header_height - slack,
        &grid.page_breaks,
    );
    let sizes = Sizes {
        widths: &widths,
        heights: &heights,
        lines: &lines,
    };
    let mut items = Vec::new();
    let mut pages = Vec::new();
    for (page, (band, chunk)) in (first_page..).zip(page_order(&bands, &chunks, printed)) {
        let rows: Vec<usize> = (0..header).chain(chunk.iter().copied()).collect();
        // AppleWorks draws the headings first, then the cells.
        let columns: Vec<(usize, f32)> = band
            .clone()
            .map(|c| (frame.first_column + c, widths[c]))
            .collect();
        let labelled: Vec<(usize, f32)> = rows.iter().map(|r| (frame.first_row + r, heights[*r])).collect();
        let cells = PageCells {
            columns: &columns,
            rows: &labelled,
            origin: (area.x, area.y),
        };
        let sum = |values: &[f32]| values.iter().sum::<f32>();
        let first = chunk.first().copied().unwrap_or(header);
        pages.push(SheetPage {
            page,
            sheet: Rect {
                x: sum(&widths[..band.start]),
                y: sum(&heights[header..first]),
                width: sum(&widths[band.clone()]),
                height: chunk.iter().map(|r| heights[*r]).sum(),
            },
            cells: (cells_area.x, cells_area.y + header_height),
        });
        let headings = heading_items(&frame, &cells, measure);
        items.extend(headings.into_iter().map(|item| PlacedItem { page, item }));
        let (item, fills) = table_item(grid, &rows, &sizes, band.clone(), cells_area, measure);
        items.extend(fills.into_iter().map(|fill| PlacedItem { page, item: fill }));
        items.push(PlacedItem {
            page,
            item: RenderItem::Table(item),
        });
    }
    (items, pages)
}

/// Column widths and row heights of the whole grid, and the cell text's line height.
pub(super) struct Sizes<'a> {
    pub widths: &'a [f32],
    pub heights: &'a [f32],
    pub lines: &'a [f32],
}

/// The line height of a row: that of its largest cell text style.
fn row_line(row: &[GridCell], measure: &dyn TextMeasure) -> f32 {
    let line = |style| {
        let metrics = measure.metrics(&style);
        metrics.ascent + metrics.descent + metrics.leading
    };
    row.iter()
        .filter(|cell| !cell.text.is_empty())
        .map(|cell| line(grid_cell_style(cell)))
        .fold(line(cell_style(false)), f32::max)
}

fn column_widths(grid: &Grid, max_width: f32, measure: &dyn TextMeasure) -> Vec<f32> {
    let columns = grid.rows.first().map_or(0, Vec::len);
    if grid.column_widths.len() >= columns {
        return grid.column_widths[..columns]
            .iter()
            .map(|w| w.clamp(1.0, max_width.max(MIN_COLUMN)))
            .collect();
    }
    (0..columns)
        .map(|column| {
            let text = grid
                .rows
                .iter()
                .filter(|row| !spills(row, column))
                .filter_map(|row| row.get(column))
                .map(|cell| text_width(cell, measure))
                .fold(0.0, f32::max);
            (text + 2.0 * PADDING).clamp(MIN_COLUMN, MAX_COLUMN.min(max_width.max(MIN_COLUMN)))
        })
        .collect()
}

#[cfg(test)]
#[path = "table_layout_test.rs"]
mod tests;

#[cfg(test)]
#[path = "table_print_test.rs"]
mod print_tests;

#[cfg(test)]
#[path = "table_spill_test.rs"]
mod spill_tests;
