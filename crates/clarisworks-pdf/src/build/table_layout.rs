//! A [`Grid`] laid out as `RenderItem::Table`s, page after page.
//!
//! Columns are as wide as their widest cell text (plus padding), between [`MIN_COLUMN`] and
//! [`MAX_COLUMN`]; longer text is clipped by its cell. Columns that do not fit the content
//! width continue on later pages, the way ClarisWorks prints a wide sheet: every band of
//! columns is printed down all its rows before the next band starts.

use super::table_grid::{Grid, GridCell};
use super::PlacedItem;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem, TableItem};
use crate::style::{Alignment, FontFamily, Paragraph, ParagraphFormat, StyledText, TextStyle};

/// Narrowest and widest column, in points.
pub const MIN_COLUMN: f32 = 24.0;
pub const MAX_COLUMN: f32 = 180.0;
/// Space between the cell border and its text.
const PADDING: f32 = 3.0;
/// Cell text size (ClarisWorks' default spreadsheet font is 9–10 pt).
const CELL_SIZE: f32 = 9.0;

/// Lays `grid` out in `area` from page `first_page` on.
#[must_use]
pub fn grid_items(grid: &Grid, area: Rect, first_page: usize, measure: &dyn TextMeasure) -> Vec<PlacedItem> {
    let widths = column_widths(grid, area.width, measure);
    let metrics = measure.metrics(&cell_style(false));
    let row_height = metrics.ascent + metrics.descent + metrics.leading + 2.0 * PADDING;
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
            let item = table_item(grid, &rows, &widths, band.clone(), area, row_height, measure);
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

fn cell_style(bold: bool) -> TextStyle {
    TextStyle {
        family: FontFamily::Sans,
        size: CELL_SIZE,
        bold,
        ..TextStyle::default()
    }
}

fn column_widths(grid: &Grid, max_width: f32, measure: &dyn TextMeasure) -> Vec<f32> {
    let columns = grid.rows.first().map_or(0, Vec::len);
    (0..columns)
        .map(|column| {
            let text = grid
                .rows
                .iter()
                .filter_map(|row| row.get(column))
                .map(|cell| text_width(cell, measure))
                .fold(0.0, f32::max);
            (text + 2.0 * PADDING).clamp(MIN_COLUMN, MAX_COLUMN.min(max_width.max(MIN_COLUMN)))
        })
        .collect()
}

fn text_width(cell: &GridCell, measure: &dyn TextMeasure) -> f32 {
    let style = cell_style(cell.bold);
    cell.text.chars().map(|c| measure.advance(&style, c)).sum()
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
) -> TableItem {
    let column_widths = widths[band.clone()].to_vec();
    let mut cells = Vec::new();
    for (line, &row) in rows.iter().enumerate() {
        let mut x = area.x;
        for (column, width) in band.clone().zip(&column_widths) {
            let cell = &grid.rows[row][column];
            if !cell.text.is_empty() {
                #[allow(clippy::cast_precision_loss)] // a page holds far fewer than 2^24 rows
                let top = area.y + line as f32 * row_height;
                let rect = Rect {
                    x: x + PADDING,
                    y: top + PADDING,
                    width: width - 2.0 * PADDING,
                    height: row_height - 2.0 * PADDING,
                };
                cells.push(lay_out_block(rect, &[cell_paragraph(cell)], measure));
            }
            x += width;
        }
    }
    TableItem {
        rect: Rect {
            x: area.x,
            y: area.y,
            width: column_widths.iter().sum(),
            height: row_height * row_count(rows),
        },
        row_heights: vec![row_height; rows.len()],
        column_widths,
        cells,
        grid: true,
    }
}

#[allow(clippy::cast_precision_loss)] // a page holds far fewer than 2^24 rows
fn row_count(rows: &[usize]) -> f32 {
    rows.len() as f32
}

fn cell_paragraph(cell: &GridCell) -> Paragraph {
    let style = cell_style(cell.bold);
    Paragraph {
        runs: vec![StyledText {
            text: cell.text.clone(),
            style,
        }],
        format: ParagraphFormat {
            alignment: if cell.numeric {
                Alignment::Right
            } else {
                Alignment::Left
            },
            ..ParagraphFormat::default()
        },
        page_break_before: false,
        empty_style: style,
    }
}
