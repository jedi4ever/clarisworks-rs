//! A spreadsheet: the cells of one spreadsheet `DSET` zone's cell table.

use crate::byte_reader::ByteReader;
use crate::table::cell_table::CellTable;
use crate::table::render::{csv_cell, csv_line, text_cell};
use crate::table::sheet_cell::parse_sheet_cell;
use crate::table::sheet_geometry::{DEFAULT_COLUMN_WIDTH, DEFAULT_ROW_HEIGHT};
use crate::table::sheet_print::SheetPrint;
use crate::table::value::Cell;
use crate::Encoding;
use serde::Serialize;

/// One spreadsheet (the document itself, or a spreadsheet frame).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spreadsheet {
    /// File offset of the cell table.
    pub offset: usize,
    /// The owning `DSET` zone (1 = the document's own spreadsheet).
    pub zone_id: u16,
    /// Largest column and row index the cell table declares.
    pub max_column: u16,
    /// Largest row index the cell table declares.
    pub max_row: u16,
    /// Stored cells, by row then column. Cells whose header does not validate are left out.
    pub cells: Vec<Cell>,
    /// Width of each of the 256 columns in points; empty when not stored.
    pub column_widths: Vec<u16>,
    /// (row, height in points) for rows that are not 14 points high.
    pub row_heights: Vec<(u32, u16)>,
    /// Print range, display options and heading sizes (generations 4–5); `None` when not read.
    pub print: Option<SheetPrint>,
    /// Rows a manual page break comes before (generations 4–5; empty when none).
    pub row_breaks: Vec<u16>,
}

impl Spreadsheet {
    pub(crate) fn from_cell_table(
        reader: &ByteReader,
        table: &CellTable,
        zone_id: u16,
        generation_byte: u8,
    ) -> Self {
        let mut cells: Vec<Cell> = table
            .slots
            .iter()
            .filter_map(|slot| parse_sheet_cell(reader, slot, generation_byte))
            .collect();
        cells.sort_by_key(|cell| (cell.row, cell.column));
        Spreadsheet {
            offset: table.offset,
            zone_id,
            max_column: table.max_column,
            max_row: table.max_row,
            cells,
            column_widths: Vec::new(),
            row_heights: Vec::new(),
            print: None,
            row_breaks: Vec::new(),
        }
    }

    /// The width of a column in points (72 when not stored).
    #[must_use]
    pub fn column_width(&self, column: u32) -> f32 {
        let stored = usize::try_from(column)
            .ok()
            .and_then(|c| self.column_widths.get(c));
        stored.map_or(DEFAULT_COLUMN_WIDTH, |w| f32::from(*w))
    }

    /// The height of a row in points (14 when not listed).
    #[must_use]
    pub fn row_height(&self, row: u32) -> f32 {
        let listed = self.row_heights.iter().find(|(r, _)| *r == row);
        listed.map_or(DEFAULT_ROW_HEIGHT, |(_, h)| f32::from(*h))
    }

    /// The cell at a zero-based row and column, if one is stored.
    #[must_use]
    pub fn cell(&self, row: u32, column: u32) -> Option<&Cell> {
        self.cells
            .binary_search_by_key(&(row, column), |cell| (cell.row, cell.column))
            .ok()
            .map(|index| &self.cells[index])
    }

    /// Rows from A1 down to the last stored row, each as wide as the widest
    /// stored column (the grid libmwaw exports). One row is built at a time.
    pub fn rows(&self) -> impl Iterator<Item = Vec<Option<&Cell>>> + '_ {
        let last_row = self.cells.iter().map(|c| c.row).max();
        let width = self
            .cells
            .iter()
            .map(|c| c.column as usize + 1)
            .max()
            .unwrap_or(0);
        let mut remaining = self.cells.as_slice();
        (0..last_row.map_or(0, |r| r + 1)).map(move |row| {
            let stored = remaining.iter().take_while(|c| c.row == row).count();
            let mut line = vec![None; width];
            for cell in &remaining[..stored] {
                line[cell.column as usize] = Some(cell);
            }
            remaining = &remaining[stored..];
            line
        })
    }

    /// The grid as CSV: shown values (formula results), no header line.
    #[must_use]
    pub fn to_csv(&self, encoding: Encoding) -> String {
        let mut out = String::new();
        for row in self.rows() {
            let values: Vec<String> = row
                .iter()
                .map(|cell| cell.map_or_else(String::new, |c| csv_cell(c, encoding)))
                .collect();
            out.push_str(&csv_line(&values));
        }
        out
    }

    /// The grid as tab-separated text, numbers written like libmwaw's text output.
    #[must_use]
    pub fn to_text(&self, encoding: Encoding) -> String {
        self.rows()
            .map(|row| {
                row.iter()
                    .map(|cell| cell.map_or_else(String::new, |c| text_cell(c, encoding)))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
