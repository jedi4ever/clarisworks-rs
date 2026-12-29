//! A [`Grid`] laid out as `RenderItem::Table`s, page after page.
//!
//! Columns are as wide as their widest cell text (plus padding), between [`MIN_COLUMN`] and
//! [`MAX_COLUMN`]; text that spills into empty neighbours does not widen its column, other
//! longer text is clipped by its cell. Columns that do not fit the content width continue on
//! later pages, the way ClarisWorks prints a wide sheet: every band of columns is printed
//! down all its rows before the next band starts. Cell fills are rectangles drawn before
//! the table.

use super::table_cells::{cell_paragraph, cell_room, cell_style, spills, text_width};
use super::table_grid::Grid;
use super::PlacedItem;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem, TableItem};
use crate::style::Rgb;

/// Narrowest and widest column, in points.
pub const MIN_COLUMN: f32 = 24.0;
pub const MAX_COLUMN: f32 = 144.0;
/// Space between the cell border and its text.
const PADDING: f32 = 3.0;

/// Lays `grid` out in `area` from page `first_page` on.
#[must_use]
pub fn grid_items(grid: &Grid, area: Rect, first_page: usize, measure: &dyn TextMeasure) -> Vec<PlacedItem> {
    let widths = column_widths(grid, area.width, measure);
    let metrics = measure.metrics(&cell_style(false));
    let line_height = metrics.ascent + metrics.descent + metrics.leading;
    let row_height = grid.row_height.unwrap_or(line_height + 2.0 * PADDING);
    let header = grid.header_rows.min(grid.rows.len());
    let body_rows: Vec<usize> = (header..grid.rows.len()).collect();
    let per_page = row_capacity(area.height, row_height, header);
    let mut items = Vec::new();
    let mut page = first_page;
    for band in column_bands(&widths, area.width) {
        let chunks: Vec<&[usize]> = if body_rows.is_empty() {
            vec![&[]]
        } else {
            body_rows.chunks(per_page).collect()
        };
        for chunk in chunks {
            let rows: Vec<usize> = (0..header).chain(chunk.iter().copied()).collect();
            let (item, fills) = table_item(grid, &rows, &widths, band.clone(), area, row_height, measure);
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

/// Body rows per page below the header rows (at least one).
fn row_capacity(height: f32, row_height: f32, header: usize) -> usize {
    let rows = (height / row_height).floor();
    // Truncation is the intent: whole rows only; the value is small and not negative.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rows = rows.max(0.0) as usize;
    rows.saturating_sub(header).max(1)
}

fn column_widths(grid: &Grid, max_width: f32, measure: &dyn TextMeasure) -> Vec<f32> {
    let columns = grid.rows.first().map_or(0, Vec::len);
    if grid.column_widths.len() >= columns {
        let widest = max_width.max(MIN_COLUMN);
        return grid.column_widths[..columns]
            .iter()
            .map(|w| w.clamp(1.0, widest))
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
    widths: &[f32],
    band: std::ops::Range<usize>,
    area: Rect,
    row_height: f32,
    measure: &dyn TextMeasure,
) -> (TableItem, Vec<RenderItem>) {
    let metrics = measure.metrics(&cell_style(false));
    let line_height = metrics.ascent + metrics.descent + metrics.leading;
    let column_widths = widths[band.clone()].to_vec();
    let mut cells = Vec::new();
    let mut fills = Vec::new();
    let mut top = area.y;
    for &row in rows {
        let mut x = area.x;
        for (index, (column, width)) in band.clone().zip(&column_widths).enumerate() {
            let cell = &grid.rows[row][column];
            if let Some(fill) = cell.fill {
                fills.push(fill_item(x, top, *width, row_height, fill));
            }
            if !cell.text.is_empty() {
                let following = &column_widths[index + 1..];
                let room = cell_room(&grid.rows[row], column, *width, following, area.right() - x);
                // The text line, centred in rows lower than a padded line.
                let inset = ((row_height - line_height) / 2.0).clamp(0.0, PADDING);
                let rect = Rect {
                    x: x + PADDING,
                    y: top + inset,
                    width: room - 2.0 * PADDING,
                    height: (row_height - 2.0 * inset).max(line_height),
                };
                cells.push(lay_out_block(rect, &[cell_paragraph(cell)], measure));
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
        row_heights: vec![row_height; rows.len()],
        column_widths,
        cells,
        grid: true,
    };
    (table, fills)
}

/// A cell's background, painted before the grid and the text.
fn fill_item(x: f32, y: f32, width: f32, height: f32, fill: Rgb) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(Rect { x, y, width, height }),
        fill: Some(fill),
        stroke: None,
        stroke_width: 0.0,
        gradient: None,
    })
}
