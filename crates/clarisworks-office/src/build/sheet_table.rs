//! Grids of cells as Word tables: a laid-out [`TableItem`] (a spreadsheet frame on a page)
//! becomes a floating table at its page position with its column widths, row heights and
//! each cell's text, aligned as it was drawn.

use crate::docx::model::{Cell, Para, Piece, Row, Table};
use clarisworks_render::model::{Rect, TableItem, TextBlock};
use clarisworks_render::style::{Alignment, ParagraphFormat};

/// `table` as a floating Word table; `None` without columns or rows.
#[must_use]
pub fn floating_table(table: &TableItem) -> Option<Table> {
    let (columns, rows) = (&table.column_widths, &table.row_heights);
    if columns.is_empty() || rows.is_empty() {
        return None;
    }
    let mut grid: Vec<Vec<Cell>> = vec![vec![Cell::default(); columns.len()]; rows.len()];
    for block in &table.cells {
        let (Some(row), Some(column)) = (
            slot(rows, block.rect.y - table.rect.y),
            slot(columns, block.rect.x - table.rect.x),
        ) else {
            continue;
        };
        if let Some(para) = cell_paragraph(block, cell_rect(table, row, column)) {
            grid[row][column].paragraphs.push(para);
        }
    }
    Some(Table {
        columns: columns.clone(),
        rows: grid
            .into_iter()
            .zip(rows)
            .map(|(cells, height)| Row {
                height: Some(*height),
                cells,
            })
            .collect(),
        grid: table.grid,
        position: Some((table.rect.x, table.rect.y)),
        header_row: false,
    })
}

/// The index of the band (widths or heights from 0) that `offset` falls in.
fn slot(sizes: &[f32], offset: f32) -> Option<usize> {
    let mut start = 0.0;
    for (index, size) in sizes.iter().enumerate() {
        if offset < start + size - 0.01 {
            return (offset >= start - 1.0).then_some(index);
        }
        start += size;
    }
    None
}

fn cell_rect(table: &TableItem, row: usize, column: usize) -> Rect {
    Rect {
        x: table.rect.x + table.column_widths[..column].iter().sum::<f32>(),
        y: table.rect.y + table.row_heights[..row].iter().sum::<f32>(),
        width: table.column_widths[column],
        height: table.row_heights[row],
    }
}

/// A cell's text as one paragraph (lines joined by line breaks), aligned as drawn.
fn cell_paragraph(block: &TextBlock, cell: Rect) -> Option<Para> {
    let mut runs = Vec::new();
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    for (index, line) in block.lines.iter().filter(|l| !l.segments.is_empty()).enumerate() {
        for (number, segment) in line.segments.iter().enumerate() {
            let separator = match (index, number) {
                (0, 0) => "",
                (_, 0) => "\n",
                _ => " ",
            };
            runs.push(Piece::Text(format!("{separator}{}", segment.text), segment.style));
            left = left.min(segment.x);
            right = right.max(segment.x + segment.width);
        }
    }
    if runs.is_empty() {
        return None;
    }
    let (gap_left, gap_right) = (left - cell.x, cell.right() - right);
    let alignment = if (gap_left - gap_right).abs() < 2.0 && gap_left > 3.0 {
        Alignment::Center
    } else if gap_right < gap_left {
        Alignment::Right
    } else {
        Alignment::Left
    };
    Some(Para {
        format: ParagraphFormat {
            alignment,
            ..ParagraphFormat::default()
        },
        runs,
        ..Para::default()
    })
}

#[cfg(test)]
#[path = "sheet_table_test.rs"]
mod tests;
