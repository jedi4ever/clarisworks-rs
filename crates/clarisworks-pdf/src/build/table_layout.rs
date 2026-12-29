//! A [`Grid`] laid out as `RenderItem::Table`s, page after page.
//!
//! Spreadsheet columns and rows take their stored widths and heights (hidden rows, height 0,
//! are left out). Other columns are as wide as their widest cell text (plus padding), between
//! [`MIN_COLUMN`] and [`MAX_COLUMN`]; text that spills into empty neighbours does not widen its column, other
//! longer text is clipped by its cell (`table_cell_text`: wrapping cells break into lines,
//! and rows without a stored height grow to fit them). Columns that do not fit the content width continue on
//! later pages, the way ClarisWorks prints a wide sheet: every band of columns is printed
//! down all its rows before the next band starts. Cell fills are rectangles drawn before
//! the table.

use super::table_cell_text::{cell_block, wrapped_height, CellPlace, PADDING};
use super::table_cells::{cell_room, cell_style, grid_cell_style, spills, text_width};
use super::table_fills::fill_item;
use super::table_grid::{Grid, GridCell};
use super::PlacedItem;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem, TableItem};

/// Narrowest and widest column, in points.
pub const MIN_COLUMN: f32 = 24.0;
pub const MAX_COLUMN: f32 = 144.0;

/// Lays `grid` out in `area` from page `first_page` on.
#[must_use]
pub fn grid_items(grid: &Grid, area: Rect, first_page: usize, measure: &dyn TextMeasure) -> Vec<PlacedItem> {
    let widths = column_widths(grid, area.width, measure);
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
    let mut items = Vec::new();
    let mut page = first_page;
    for band in column_bands(&widths, area.width) {
        for chunk in row_pages(&body_rows, &heights, area.height - header_height) {
            let rows: Vec<usize> = (0..header).chain(chunk.iter().copied()).collect();
            let sizes = Sizes {
                widths: &widths,
                heights: &heights,
                lines: &lines,
            };
            let (item, fills) = table_item(grid, &rows, &sizes, band.clone(), area, measure);
            items.extend(fills.into_iter().map(|fill| PlacedItem { page, item: fill }));
            items.push(PlacedItem {
                page,
                item: RenderItem::Table(item),
            });
            page += 1;
        }
    }
    items
}

/// The body rows of each page: as many as fit `room` (at least one per page); one empty
/// page when there are none.
fn row_pages(rows: &[usize], heights: &[f32], room: f32) -> Vec<Vec<usize>> {
    let mut pages = vec![Vec::new()];
    let mut used = 0.0;
    for &row in rows {
        let last = pages.last_mut().expect("never empty");
        if !last.is_empty() && used + heights[row] > room + 0.01 {
            pages.push(vec![row]);
            used = heights[row];
        } else {
            last.push(row);
            used += heights[row];
        }
    }
    pages
}

/// Column widths and row heights of the whole grid, and the cell text's line height.
struct Sizes<'a> {
    widths: &'a [f32],
    heights: &'a [f32],
    lines: &'a [f32],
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

/// Consecutive column ranges that each fit `width` (a band holds at least one column).
fn column_bands(widths: &[f32], width: f32) -> Vec<std::ops::Range<usize>> {
    let mut bands = Vec::new();
    let (mut start, mut used) = (0, 0.0);
    for (index, w) in widths.iter().enumerate() {
        if index > start && used + w > width + 0.01 {
            bands.push(start..index);
            (start, used) = (index, 0.0);
        }
        used += w;
    }
    if start < widths.len() {
        bands.push(start..widths.len());
    }
    bands
}

fn table_item(
    grid: &Grid,
    rows: &[usize],
    sizes: &Sizes,
    band: std::ops::Range<usize>,
    area: Rect,
    measure: &dyn TextMeasure,
) -> (TableItem, Vec<RenderItem>) {
    let column_widths = sizes.widths[band.clone()].to_vec();
    let mut cells = Vec::new();
    let mut clips = Vec::new();
    let mut fills = Vec::new();
    let mut top = area.y;
    for &row in rows {
        let (row_height, line) = (sizes.heights[row], sizes.lines[row]);
        let mut x = area.x;
        for (index, (column, width)) in band.clone().zip(&column_widths).enumerate() {
            let cell = &grid.rows[row][column];
            if let Some(fill) = cell.fill {
                fills.push(fill_item(x, top, *width, row_height, fill));
            }
            if !cell.text.is_empty() {
                let following = &column_widths[index + 1..];
                let place = CellPlace {
                    x,
                    top,
                    room: cell_room(&grid.rows[row], column, *width, following, area.right() - x),
                    row_height,
                    line,
                };
                let (block, clip) = cell_block(cell, &place, measure);
                cells.push(block);
                clips.push(clip);
            }
            x += width;
        }
        top += row_height;
    }
    let table = TableItem {
        rect: Rect {
            x: area.x,
            y: area.y,
            width: column_widths.iter().sum(),
            height: top - area.y,
        },
        row_heights: rows.iter().map(|row| sizes.heights[*row]).collect(),
        column_widths,
        cells,
        clips,
        grid: true,
    };
    (table, fills)
}

#[cfg(test)]
#[path = "table_layout_test.rs"]
mod tests;
