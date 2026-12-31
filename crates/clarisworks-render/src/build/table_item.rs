//! One page of a table: the cells of a column band and its rows as a `TableItem`, and the
//! fill rectangles drawn under it.

use super::table_borders::border_lines;
use super::table_cell_text::{cell_block, CellPlace};
use super::table_cells::{cell_room, left_room};
use super::table_fills::fill_item;
use super::table_grid::Grid;
use super::table_layout::Sizes;
use super::table_spill::{carried_into, Carried};
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem, TableItem};

/// The table item of `rows` and the columns in `band`, laid out from `area`'s corner.
pub fn table_item(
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
    let mut borders = Vec::new();
    let printed = grid.print.is_some();
    let mut top = area.y;
    for &row in rows {
        let (row_height, line) = (sizes.heights[row], sizes.lines[row]);
        let carried = carried_into(&grid.rows[row], &band, sizes.widths, measure).filter(|_| printed);
        if let Some(Carried { column, back, shown }) = carried {
            let place = CellPlace {
                x: area.x - back,
                top,
                room: back + shown,
                row_height,
                line,
                bottom_aligned: true,
            };
            let (block, mut clip) = cell_block(&grid.rows[row][column], &place, measure);
            clip.x = area.x;
            clip.width = shown;
            cells.push(block);
            clips.push(clip);
        }
        let mut x = area.x;
        for (index, (column, width)) in band.clone().zip(&column_widths).enumerate() {
            let cell = &grid.rows[row][column];
            if let Some(fill) = cell.fill {
                fills.push(fill_item(x, top, *width, row_height, fill));
            }
            borders.extend(border_lines(
                cell.borders,
                Rect {
                    x,
                    y: top,
                    width: *width,
                    height: row_height,
                },
            ));
            if !cell.text.is_empty() {
                let following = &column_widths[index + 1..];
                let back = left_room(&grid.rows[row], column, &column_widths[..index]);
                // A printed sheet's text stops at its band's end (it goes on on the next page).
                let edge = if printed {
                    width + following.iter().sum::<f32>()
                } else {
                    area.right() - x
                };
                let place = CellPlace {
                    x: x - back,
                    top,
                    room: back + cell_room(&grid.rows[row], column, *width, following, edge),
                    row_height,
                    line,
                    bottom_aligned: printed,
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
        grid: grid.print.is_none_or(|frame| frame.cell_grid),
    };
    fills.extend(borders);
    (table, fills)
}
