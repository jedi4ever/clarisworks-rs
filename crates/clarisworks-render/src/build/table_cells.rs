//! One table cell: its style, text width, room to spill into, and paragraph.

use super::table_grid::GridCell;
use crate::layout::TextMeasure;
use crate::style::{Alignment, FontFamily, Paragraph, ParagraphFormat, StoredBreak, StyledText, TextStyle};
use clarisworks::{Cell, CellAlignment, CellValue};

/// Cell text size (ClarisWorks' default spreadsheet font is 9–10 pt).
const CELL_SIZE: f32 = 9.0;

/// Cell text style: sans at [`CELL_SIZE`], bold for field names.
pub fn cell_style(bold: bool) -> TextStyle {
    TextStyle {
        family: FontFamily::Sans,
        size: CELL_SIZE,
        bold,
        ..TextStyle::default()
    }
}

/// The style a grid cell's text is drawn in: its own font, else [`cell_style`].
pub fn grid_cell_style(cell: &GridCell) -> TextStyle {
    cell.style.unwrap_or_else(|| cell_style(cell.bold))
}

/// Advance width of the cell's text on one line.
pub fn text_width(cell: &GridCell, measure: &dyn TextMeasure) -> f32 {
    let style = grid_cell_style(cell);
    cell.text.chars().map(|c| measure.advance(&style, c)).sum()
}

/// Whether the cell's text may run on over the empty cell to its right, as spreadsheet
/// text does (numbers and field names stay in their column).
pub fn spills(row: &[GridCell], column: usize) -> bool {
    let next_empty = row.get(column + 1).is_some_and(|next| next.text.is_empty());
    let flows_right = |cell: &GridCell| matches!(cell.align, CellAlignment::General | CellAlignment::Left);
    row.get(column)
        .is_some_and(|cell| !cell.numeric && !cell.bold && !cell.wrap && flows_right(cell))
        && next_empty
}

/// The width a cell's text may use: its column, plus the following empty cells when it
/// spills; the last text of a row may run on to the edge of the content area (`to_edge`).
pub fn cell_room(row: &[GridCell], column: usize, width: f32, following: &[f32], to_edge: f32) -> f32 {
    if !spills(row, column) {
        return width;
    }
    let empty = following
        .iter()
        .zip(&row[column + 1..])
        .take_while(|(_, cell)| cell.text.is_empty())
        .count();
    if empty == following.len() {
        to_edge.max(width)
    } else {
        width + following[..empty].iter().sum::<f32>()
    }
}

/// The width right-aligned text may use left of its cell: the empty cells before it in the
/// row (`preceding`: their widths, nearest last), as AppleWorks lets such text run left.
pub fn left_room(row: &[GridCell], column: usize, preceding: &[f32]) -> f32 {
    let Some(cell) = row.get(column) else {
        return 0.0;
    };
    if cell.numeric || cell.wrap || cell.align != CellAlignment::Right {
        return 0.0;
    }
    preceding
        .iter()
        .rev()
        .zip(row[..column].iter().rev())
        .take_while(|(_, cell)| cell.text.is_empty())
        .map(|(width, _)| width)
        .sum()
}

/// The cell as one paragraph in its format's alignment; general: numbers right-aligned,
/// text left-aligned.
pub fn cell_paragraph(cell: &GridCell) -> Paragraph {
    let style = grid_cell_style(cell);
    Paragraph {
        runs: vec![StyledText::plain(cell.text.clone(), style)],
        format: ParagraphFormat {
            alignment: match cell.align {
                CellAlignment::Center => Alignment::Center,
                CellAlignment::Right => Alignment::Right,
                CellAlignment::General if cell.numeric => Alignment::Right,
                CellAlignment::General | CellAlignment::Left => Alignment::Left,
            },
            ..ParagraphFormat::default()
        },
        page_break_before: false,
        column_break_before: false,
        empty_style: style,
        mark_style: None,
        section: None,
        stored: StoredBreak::default(),
    }
}

/// Whether a sheet cell keeps to its cell like a number, and its alignment: error results do
/// and a general one is centred (AppleWorks prints `#DIV/0!` so: `Financial Statement
/// Analysis`).
pub fn numeric_and_alignment(cell: &Cell) -> (bool, CellAlignment) {
    match (cell.value.shown(), cell.format.alignment) {
        (CellValue::Error(_), CellAlignment::General) => (true, CellAlignment::Center),
        (CellValue::Error(_), align) => (true, align),
        (shown, align) => (shown.number().is_some(), align),
    }
}
