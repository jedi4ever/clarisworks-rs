//! Grids of cells as Word tables: a laid-out [`TableItem`] (a spreadsheet frame on a page)
//! becomes a floating table at its page position with its column widths, row heights and
//! each cell's text, aligned as it was drawn. Text that our layout lets run over empty
//! neighbour cells (as spreadsheets draw it) goes into its own cell merged with the cells
//! it covers (`w:gridSpan`), so Word neither wraps it in a narrow column nor clips it.

use super::cell_text::{cell_paragraph, meet, slot, text_columns};
use crate::docx::model::{Cell, Row, Table};
use clarisworks_render::model::{Rect, TableItem, TextBlock};

/// `table` as a floating Word table; `None` without columns or rows.
#[must_use]
pub fn floating_table(table: &TableItem) -> Option<Table> {
    let (columns, rows) = (&table.column_widths, &table.row_heights);
    if columns.is_empty() || rows.is_empty() {
        return None;
    }
    let mut placed: Vec<(usize, usize, usize, usize, &TextBlock)> = Vec::new();
    for (index, block) in table.cells.iter().enumerate() {
        let Some(row) = slot(rows, block.rect.y - table.rect.y) else {
            continue;
        };
        let room = table
            .clips
            .get(index)
            .map_or(block.rect, |clip| meet(&block.rect, clip));
        if let Some((own, first, last)) = text_columns(table, block, &room) {
            placed.push((row, own, first, last, block));
        }
    }
    placed.sort_by_key(|&(row, own, ..)| (row, own));
    let mut grid: Vec<Vec<Cell>> = vec![vec![Cell::default(); columns.len()]; rows.len()];
    let mut covered = vec![vec![false; columns.len()]; rows.len()];
    let mut next_free = vec![0; rows.len()];
    let mut previous: Option<(usize, usize, usize, usize)> = None;
    for (index, &(row, own, first, last, block)) in placed.iter().enumerate() {
        // Two texts in one cell share the first one's (merged) cell.
        let (first, last) = match previous {
            Some((r, o, f, l)) if (r, o) == (row, own) => (f, l),
            _ => {
                // A span stops before the next text's own cell and after the previous span.
                let next_own = placed[index + 1..]
                    .iter()
                    .find(|other| other.0 == row && other.1 > own)
                    .map_or(usize::MAX, |other| other.1);
                (
                    first.max(next_free[row]).min(own),
                    last.min(next_own - 1).max(own),
                )
            }
        };
        previous = Some((row, own, first, last));
        if let Some(para) = cell_paragraph(block, cell_rect(table, row, first, last)) {
            let cell = &mut grid[row][first];
            cell.paragraphs.push(para);
            cell.span = last - first + 1;
            covered[row][first + 1..=last].fill(true);
            next_free[row] = last + 1;
        }
    }
    Some(Table {
        columns: columns.clone(),
        rows: grid
            .into_iter()
            .zip(covered)
            .zip(rows)
            .map(|((cells, covered), height)| Row {
                height: Some(*height),
                cells: cells
                    .into_iter()
                    .zip(covered)
                    .filter_map(|(cell, covered)| (!covered).then_some(cell))
                    .collect(),
            })
            .collect(),
        grid: table.grid,
        position: Some((table.rect.x, table.rect.y)),
        header_row: false,
    })
}

/// The rectangle of columns `first..=last` in `row`.
fn cell_rect(table: &TableItem, row: usize, first: usize, last: usize) -> Rect {
    Rect {
        x: table.rect.x + table.column_widths[..first].iter().sum::<f32>(),
        y: table.rect.y + table.row_heights[..row].iter().sum::<f32>(),
        width: table.column_widths[first..=last].iter().sum(),
        height: table.row_heights[row],
    }
}

#[cfg(test)]
#[path = "sheet_table_test.rs"]
mod tests;
