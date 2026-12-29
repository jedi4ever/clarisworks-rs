//! Spreadsheets and databases as GFM pipe tables.
//!
//! A database's header row is its field names. A spreadsheet has no header row in the file
//! (its first row is often a title or data), so the header is the column letters `A`, `B`,
//! `C` …, as ClarisWorks shows them. Cell text is the parser's own text rendering (as in
//! `cwk text` and the PDF table), escaped for a cell. A column whose filled cells are all
//! numbers is right-aligned; empty rows above and below the data are left out. Tables are capped at [`MAX_TABLE_ROWS`] rows and
//! [`MAX_TABLE_COLUMNS`] columns; a note under the table says what was left out.

use super::escape::escape_cell;
use crate::build::table_grid::{main_table_grid, Grid, GridCell};
use clarisworks::{column_name, Document, DocumentKind, Encoding, Spreadsheet};

/// Most body rows written per table.
pub const MAX_TABLE_ROWS: usize = 2000;
/// Most columns written per table.
pub const MAX_TABLE_COLUMNS: usize = 64;

/// A table as Markdown, and a note about what was cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownTable {
    /// The GFM pipe table.
    pub markdown: String,
    /// What was cut (rows or columns past the limits), when anything was.
    pub truncated: Option<String>,
}

/// The document's own table (spreadsheet and database documents).
#[must_use]
pub fn main_table(doc: &Document, encoding: Encoding) -> Option<MarkdownTable> {
    let grid = main_table_grid(doc, encoding)?;
    pipe_table(&grid)
}

/// Every spreadsheet that is not the document's own table (spreadsheet frames).
#[must_use]
pub fn frame_tables(doc: &Document, encoding: Encoding) -> Vec<MarkdownTable> {
    let main = (doc.header.kind == DocumentKind::Spreadsheet).then_some(1);
    doc.spreadsheets
        .iter()
        .filter(|sheet| Some(sheet.zone_id) != main)
        .filter_map(|sheet| pipe_table(&sheet_grid(sheet, encoding)))
        .collect()
}

fn sheet_grid(sheet: &Spreadsheet, encoding: Encoding) -> Grid {
    let rows = sheet
        .to_text(encoding)
        .split('\n')
        .map(|line| {
            line.split('\t')
                .map(|text| GridCell {
                    text: text.to_string(),
                    ..GridCell::default()
                })
                .collect()
        })
        .collect();
    Grid {
        rows,
        ..Grid::default()
    }
}

/// The grid as a pipe table; `None` when it has no visible cell.
#[must_use]
pub fn pipe_table(grid: &Grid) -> Option<MarkdownTable> {
    let filled = |row: &Vec<GridCell>| row.iter().rposition(|c| !c.text.trim().is_empty()).map(|i| i + 1);
    let width = grid.rows.iter().filter_map(filled).max()?;
    let columns = width.min(MAX_TABLE_COLUMNS);
    let (header, body): (Vec<String>, &[Vec<GridCell>]) = if grid.header_rows > 0 {
        let names = (0..columns)
            .map(|i| {
                grid.rows[0]
                    .get(i)
                    .map_or_else(String::new, |c| escape_cell(&c.text))
            })
            .collect();
        (names, &grid.rows[1..])
    } else {
        let letters = (0..columns).map(|i| column_name(u32::try_from(i).unwrap_or(u32::MAX)));
        (letters.collect(), &grid.rows[..])
    };
    let first = body.iter().position(|row| filled(row).is_some()).unwrap_or(0);
    let last = body
        .iter()
        .rposition(|row| filled(row).is_some())
        .map_or(0, |i| i + 1);
    let body = &body[first..last.max(first)];
    let shown = &body[..body.len().min(MAX_TABLE_ROWS)];
    let mut lines = vec![row_line(&header), delimiter_line(shown, columns)];
    for row in shown {
        let cells: Vec<String> = (0..columns)
            .map(|i| row.get(i).map_or_else(String::new, |c| escape_cell(&c.text)))
            .collect();
        lines.push(row_line(&cells));
    }
    let (rows_cut, columns_cut) = (body.len() - shown.len(), width - columns);
    let truncated = (rows_cut > 0 || columns_cut > 0)
        .then(|| format!("Table truncated: {rows_cut} more rows and {columns_cut} more columns not shown."));
    Some(MarkdownTable {
        markdown: lines.join("\n"),
        truncated,
    })
}

fn row_line(cells: &[String]) -> String {
    let padded: Vec<String> = cells
        .iter()
        .map(|c| {
            if c.is_empty() {
                " ".into()
            } else {
                format!(" {c} ")
            }
        })
        .collect();
    format!("|{}|", padded.join("|"))
}

/// `| --- | ---: |`: right-aligned where every filled cell is a number.
fn delimiter_line(rows: &[Vec<GridCell>], columns: usize) -> String {
    let cells: Vec<String> = (0..columns)
        .map(|i| {
            let filled: Vec<&GridCell> = rows
                .iter()
                .filter_map(|r| r.get(i))
                .filter(|c| !c.text.trim().is_empty())
                .collect();
            let numeric = !filled.is_empty() && filled.iter().all(|c| c.numeric);
            if numeric { " ---: " } else { " --- " }.to_string()
        })
        .collect();
    format!("|{}|", cells.join("|"))
}

#[cfg(test)]
#[path = "tables_test.rs"]
mod tests;
