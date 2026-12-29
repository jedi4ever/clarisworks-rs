//! The main table of a spreadsheet or database document as rows of cell text.
//!
//! Cell text is the parser's own text rendering (`Spreadsheet::to_text`, `Database::to_text`:
//! tab-separated, numbers and dates as libmwaw's text output writes them), so the PDF shows
//! the same values as `cwk text`. Numbers are flagged to be right-aligned. A database gets its
//! field names as a header row, repeated on every page.

use crate::style::Rgb;
use clarisworks::{CellValue, Document, DocumentKind, Encoding, Spreadsheet};

/// ClarisWorks' row height when a row has none of its own (libmwaw
/// `ClarisWksSpreadsheet`, row height zone).
const DEFAULT_ROW_HEIGHT: f32 = 14.0;

/// One cell's text and how it is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridCell {
    pub text: String,
    /// Right-aligned (a number or a formula with a number result).
    pub numeric: bool,
    /// Drawn bold (field names).
    pub bold: bool,
    /// Background from the cell's style (spreadsheets; white is left out).
    pub fill: Option<Rgb>,
}

/// Rows of cells; the first `header_rows` repeat at the top of every page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grid {
    pub rows: Vec<Vec<GridCell>>,
    pub header_rows: usize,
    /// Column widths in points stored with the table (spreadsheets); empty: measure the text.
    pub column_widths: Vec<f32>,
    /// Row height stored with the table; `None`: fit the text.
    pub row_height: Option<f32>,
}

/// The grid of the document's own table; `None` for other kinds or an empty table.
#[must_use]
pub fn main_table_grid(doc: &Document, encoding: Encoding) -> Option<Grid> {
    let grid = match doc.header.kind {
        DocumentKind::Spreadsheet => {
            let sheet = doc.main_spreadsheet()?;
            let numeric: Vec<Vec<bool>> = sheet
                .rows()
                .map(|row| {
                    row.iter()
                        .map(|cell| cell.is_some_and(|c| is_number(&c.value)))
                        .collect()
                })
                .collect();
            let mut rows = text_rows(&sheet.to_text(encoding), &numeric);
            add_fills(doc, sheet, &mut rows);
            Grid {
                rows,
                header_rows: 0,
                column_widths: sheet.column_widths.iter().map(|&w| f32::from(w) * 2.0).collect(),
                row_height: (!sheet.column_widths.is_empty()).then_some(DEFAULT_ROW_HEIGHT),
            }
        }
        DocumentKind::Database => {
            let db = doc.main_database()?;
            let numeric: Vec<Vec<bool>> = db
                .records
                .iter()
                .map(|record| record.iter().map(is_number).collect())
                .collect();
            let names = db.fields.iter().map(|field| GridCell {
                text: encoding.decode(&field.name),
                numeric: false,
                bold: true,
                fill: None,
            });
            let mut rows = vec![names.collect::<Vec<_>>()];
            if !db.records.is_empty() {
                rows.extend(text_rows(&db.to_text(encoding), &numeric));
            }
            Grid {
                rows,
                header_rows: 1,
                ..Grid::default()
            }
        }
        _ => return None,
    };
    let grid = trimmed(grid);
    (!grid.rows.is_empty()).then_some(grid)
}

fn is_number(value: &CellValue) -> bool {
    value.shown().number().is_some()
}

fn text_rows(text: &str, numeric: &[Vec<bool>]) -> Vec<Vec<GridCell>> {
    text.split('\n')
        .enumerate()
        .map(|(row, line)| {
            line.split('\t')
                .enumerate()
                .map(|(column, text)| GridCell {
                    text: text.to_string(),
                    numeric: numeric
                        .get(row)
                        .and_then(|r| r.get(column))
                        .copied()
                        .unwrap_or(false),
                    bold: false,
                    fill: None,
                })
                .collect()
        })
        .collect()
}

/// Sets the fill of every styled cell, growing the rows for cells that hold only a fill.
fn add_fills(doc: &Document, sheet: &Spreadsheet, rows: &mut Vec<Vec<GridCell>>) {
    const WHITE: clarisworks::Rgb = clarisworks::Rgb {
        r: 0xff,
        g: 0xff,
        b: 0xff,
    };
    for cell in &sheet.cells {
        let Some(fill) = cell.style.and_then(|style| doc.cell_fill(style)) else {
            continue;
        };
        let (Ok(row), Ok(column)) = (usize::try_from(cell.row), usize::try_from(cell.column)) else {
            continue;
        };
        if fill == WHITE || row > usize::from(sheet.max_row) || column > usize::from(sheet.max_column) {
            continue;
        }
        if rows.len() <= row {
            rows.resize(row + 1, Vec::new());
        }
        if rows[row].len() <= column {
            rows[row].resize(column + 1, GridCell::default());
        }
        rows[row][column].fill = Some(Rgb {
            red: fill.r,
            green: fill.g,
            blue: fill.b,
        });
    }
}

/// Drops empty rows and columns at the end, and makes every row as wide as the widest.
fn trimmed(mut grid: Grid) -> Grid {
    let blank = |cell: &GridCell| cell.text.trim().is_empty() && cell.fill.is_none();
    while grid.rows.len() > grid.header_rows && grid.rows.last().is_some_and(|row| row.iter().all(blank)) {
        grid.rows.pop();
    }
    let width = grid
        .rows
        .iter()
        .map(|row| {
            row.iter()
                .rposition(|cell| !blank(cell))
                .map_or(0, |last| last + 1)
        })
        .max()
        .unwrap_or(0);
    for row in &mut grid.rows {
        row.resize(width, GridCell::default());
    }
    if width == 0 {
        grid.rows.clear();
    }
    grid
}
