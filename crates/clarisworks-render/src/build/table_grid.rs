//! The main table of a spreadsheet or database document as rows of cell text.
//!
//! Cell text is the parser's own text rendering (`Spreadsheet::to_text`, `Database::to_text`:
//! tab-separated, numbers and dates as libmwaw's text output writes them), so the PDF shows
//! the same values as `cwk text`. Numbers are flagged to be right-aligned. A database gets its
//! field names as a header row, repeated on every page. A spreadsheet cell's style gives its
//! format (alignment), font and fill (`table_fills`); the sheet's stored geometry gives the
//! column widths and row heights.

use super::run_style::run_style;
pub use super::sheet_print_grid::printed_table_grid;
pub use super::sheet_print_grid::SheetFrame;
use super::table_cells::numeric_and_alignment;
use super::table_fills::add_fills;
use crate::style::{Rgb, TextStyle};
use clarisworks::{CellAlignment, CellValue, Document, DocumentKind, Encoding, Spreadsheet};

/// One cell's text and how it is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridCell {
    /// The cell's text as shown (formatted value).
    pub text: String,
    /// Right-aligned (a number or a formula with a number result).
    pub numeric: bool,
    /// Drawn bold (field names).
    pub bold: bool,
    /// The cell format's alignment (`General`: numbers right, text left).
    pub align: CellAlignment,
    /// The font of the cell's style (spreadsheets); `None`: the default cell text style.
    pub style: Option<TextStyle>,
    /// Background from the cell's style (spreadsheets; white is left out).
    pub fill: Option<Rgb>,
    /// The cell format's wrap flag: the text breaks into lines inside its column;
    /// otherwise it stays on one line, clipped by the cell (or the empty cells it spills over).
    pub wrap: bool,
    /// Border lines on the cell's sides (`clarisworks::BORDER_LEFT` …).
    pub borders: u8,
}

/// Rows of cells; the first `header_rows` repeat at the top of every page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grid {
    /// Rows of cells, top to bottom.
    pub rows: Vec<Vec<GridCell>>,
    /// How many leading rows repeat at the top of every page.
    pub header_rows: usize,
    /// Stored column widths in points (spreadsheets); empty: sized by their text.
    pub column_widths: Vec<f32>,
    /// Stored height of each row in points, 0 = hidden (spreadsheets); empty: fit the text.
    pub row_heights: Vec<f32>,
    /// A spreadsheet printed with its saved print settings (range, headings, grid).
    pub print: Option<SheetFrame>,
    /// Rows (grid indexes) a page starts at: the sheet's saved page breaks.
    pub page_breaks: Vec<usize>,
}

/// The grid of the document's own table; `None` for other kinds or an empty table.
#[must_use]
pub fn main_table_grid(doc: &Document, encoding: Encoding) -> Option<Grid> {
    let grid = match doc.header.kind {
        DocumentKind::Spreadsheet => {
            let sheet = doc.main_spreadsheet()?;
            let mut rows = sheet_rows(doc, sheet, encoding);
            add_fills(doc, sheet, &mut rows);
            sheet_grid(sheet, rows)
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
                bold: true,
                ..GridCell::default()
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

/// A spreadsheet's rows with its stored geometry: when the file stores column widths or a
/// row-height list, every row gets its height (listed, else 14 points) and every column its
/// width; otherwise both are measured from the text.
fn sheet_grid(sheet: &Spreadsheet, rows: Vec<Vec<GridCell>>) -> Grid {
    let index = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let column_widths = if sheet.column_widths.is_empty() {
        Vec::new()
    } else {
        (0..columns).map(|c| sheet.column_width(index(c))).collect()
    };
    let stored = !sheet.column_widths.is_empty() || !sheet.row_heights.is_empty();
    let row_heights = if stored {
        (0..rows.len()).map(|r| sheet.row_height(index(r))).collect()
    } else {
        Vec::new()
    };
    Grid {
        rows,
        header_rows: 0,
        column_widths,
        row_heights,
        print: None,
        page_breaks: Vec::new(),
    }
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
                    ..GridCell::default()
                })
                .collect()
        })
        .collect()
}

/// Spreadsheet rows: each cell's shown text (number formats applied), one line, in the
/// alignment and font of its style.
pub(super) fn sheet_rows(doc: &Document, sheet: &Spreadsheet, encoding: Encoding) -> Vec<Vec<GridCell>> {
    sheet
        .rows()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    let Some(cell) = cell else {
                        return GridCell::default();
                    };
                    let (numeric, align) = numeric_and_alignment(cell);
                    GridCell {
                        text: cell.shown_text(encoding).replace(['\n', '\r'], " "),
                        numeric,
                        bold: false,
                        align,
                        style: cell.font.as_ref().map(|font| run_style(doc, font)),
                        fill: None,
                        wrap: cell.format.wrap,
                        borders: cell.format.borders,
                    }
                })
                .collect()
        })
        .collect()
}

/// Drops empty rows and columns at the end (a filled cell is not empty), and makes every row
/// as wide as the widest.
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
