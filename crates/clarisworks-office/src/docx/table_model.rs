//! Tables of the DOCX model (`model.rs`): in the text flow or floating on the page.

use super::model::Para;
use clarisworks_render::style::Rgb;

/// A table: column widths, rows of cells.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
    /// Column widths in points.
    pub columns: Vec<f32>,
    /// The rows.
    pub rows: Vec<Row>,
    /// Draw single cell borders.
    pub grid: bool,
    /// A floating table's top-left corner on the page (else in the text flow).
    pub position: Option<(f32, f32)>,
    /// The first row repeats on every page (a database's field names).
    pub header_row: bool,
}

/// A table row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    /// Exact height in points (`None`: as the text needs).
    pub height: Option<f32>,
    /// The cells, one per column.
    pub cells: Vec<Cell>,
}

/// A table cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The cell's paragraphs (at least one is written).
    pub paragraphs: Vec<Para>,
    /// Background colour.
    pub fill: Option<Rgb>,
    /// Grid columns the cell covers, from its own (1: just its own; the row then has one
    /// cell fewer for each column merged in).
    pub span: usize,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            paragraphs: Vec::new(),
            fill: None,
            span: 1,
        }
    }
}
