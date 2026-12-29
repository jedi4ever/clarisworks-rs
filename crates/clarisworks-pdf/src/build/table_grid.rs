//! The main table of a spreadsheet or database document as rows of cell text.
//!
//! Cell text is the parser's own text rendering (`Spreadsheet::to_text`, `Database::to_text`:
//! tab-separated, numbers and dates as libmwaw's text output writes them), so the PDF shows
//! the same values as `cwk text`. Numbers are flagged to be right-aligned. A database gets its
//! field names as a header row, repeated on every page.

use super::text_runs::run_style;
use crate::style::TextStyle;
use clarisworks::{CellAlignment, CellValue, Document, DocumentKind, Encoding, Spreadsheet};

/// One cell's text and how it is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridCell {
    pub text: String,
    /// Right-aligned (a number or a formula with a number result).
    pub numeric: bool,
    /// Drawn bold (field names).
    pub bold: bool,
    /// The cell format's alignment (`General`: numbers right, text left).
    pub align: CellAlignment,
    /// The font of the cell's style (spreadsheets); `None`: the default cell text style.
    pub style: Option<TextStyle>,
}

/// Rows of cells; the first `header_rows` repeat at the top of every page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grid {
    pub rows: Vec<Vec<GridCell>>,
    pub header_rows: usize,
    /// Stored column widths in points (spreadsheets); empty: sized by their text.
    pub column_widths: Vec<f32>,
    /// Stored height of each row in points, 0 = hidden (spreadsheets); empty: one height.
    pub row_heights: Vec<f32>,
}

/// The grid of the document's own table; `None` for other kinds or an empty table.
#[must_use]
pub fn main_table_grid(doc: &Document, encoding: Encoding) -> Option<Grid> {
    let grid = match doc.header.kind {
        DocumentKind::Spreadsheet => {
            let sheet = doc.main_spreadsheet()?;
            let rows = sheet_rows(doc, sheet, encoding);
            let stored = |has: bool, count: usize, size: &dyn Fn(u32) -> f32| {
                (has).then(|| {
                    (0..count)
                        .map(|i| size(u32::try_from(i).unwrap_or(u32::MAX)))
                        .collect()
                })
            };
            let columns = rows.first().map_or(0, Vec::len);
            Grid {
                column_widths: stored(!sheet.column_widths.is_empty(), columns, &|c| {
                    sheet.column_width(c)
                })
                .unwrap_or_default(),
                row_heights: stored(!sheet.row_heights.is_empty(), rows.len(), &|r| {
                    sheet.row_height(r)
                })
                .unwrap_or_default(),
                rows,
                header_rows: 0,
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
                align: CellAlignment::General,
                style: None,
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
                    align: CellAlignment::General,
                    style: None,
                })
                .collect()
        })
        .collect()
}

/// Spreadsheet rows: each cell's shown text (number formats applied), one line.
fn sheet_rows(doc: &Document, sheet: &Spreadsheet, encoding: Encoding) -> Vec<Vec<GridCell>> {
    sheet
        .rows()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    cell.map_or_else(GridCell::default, |cell| GridCell {
                        text: cell.shown_text(encoding).replace(['\n', '\r'], " "),
                        numeric: is_number(&cell.value),
                        bold: false,
                        align: cell.format.alignment,
                        style: cell.font.as_ref().map(|font| run_style(doc, font)),
                    })
                })
                .collect()
        })
        .collect()
}

/// Drops empty rows and columns at the end, and makes every row as wide as the widest.
fn trimmed(mut grid: Grid) -> Grid {
    let blank = |cell: &GridCell| cell.text.trim().is_empty();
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
