//! A database document as one Word table: the field names as a header row repeated on every
//! page, then one row per record with the values `cwk csv` writes, column widths shared out
//! over the page's text width by the longest value in each column.

use super::csv::parse_csv;
use super::{geometry, page_spec};
use crate::docx::model::{Block, Cell, DocxDocument, Para, Piece, Row, Section, Table};
use clarisworks::{Document, Encoding};
use clarisworks_render::style::TextStyle;

/// Type size of the table text.
const SIZE: f32 = 10.0;

/// The database of `doc` (zone 1) as a table document; empty without one.
#[must_use]
pub fn database_document(doc: &Document, encoding: Encoding) -> DocxDocument {
    let geometry = geometry(doc);
    let rows = doc
        .main_database()
        .map(|db| parse_csv(&db.to_csv(encoding)))
        .unwrap_or_default();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut blocks = Vec::new();
    if width > 0 {
        blocks.push(Block::Table(table(&rows, width, geometry.content.width)));
    }
    blocks.push(Block::Paragraph(Para::default()));
    DocxDocument {
        sections: vec![Section {
            page: page_spec(&geometry),
            new_page: true,
            blocks,
            ..Section::default()
        }],
        ..DocxDocument::default()
    }
}

fn table(rows: &[Vec<String>], width: usize, room: f32) -> Table {
    let longest: Vec<usize> = (0..width)
        .map(|column| {
            rows.iter()
                .filter_map(|row| row.get(column))
                .map(|value| value.lines().map(|l| l.chars().count()).max().unwrap_or(0))
                .max()
                .unwrap_or(0)
                .clamp(3, 40)
        })
        .collect();
    let total: usize = longest.iter().sum();
    // Character counts are small (at most 40 per column), exact in f32.
    #[allow(clippy::cast_precision_loss)]
    let columns = longest.iter().map(|&n| room * n as f32 / total as f32).collect();
    let rows = rows
        .iter()
        .enumerate()
        .map(|(index, values)| Row {
            height: None,
            cells: (0..width)
                .map(|column| cell(values.get(column).map_or("", String::as_str), index == 0))
                .collect(),
        })
        .collect();
    Table {
        columns,
        rows,
        grid: true,
        position: None,
        header_row: true,
    }
}

fn cell(value: &str, header: bool) -> Cell {
    let style = TextStyle {
        size: SIZE,
        bold: header,
        ..TextStyle::default()
    };
    let runs = if value.is_empty() {
        Vec::new()
    } else {
        vec![Piece::Text(value.to_string(), style)]
    };
    Cell {
        paragraphs: vec![Para {
            runs,
            mark: Some(style),
            ..Para::default()
        }],
        fill: None,
        span: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_follow_the_longest_values_and_the_header_is_bold() {
        let rows = vec![
            vec!["Name".to_string(), "Age".to_string()],
            vec!["A much longer name".to_string()],
        ];
        let table = table(&rows, 2, 400.0);
        assert!(table.columns[0] > table.columns[1]);
        assert!((table.columns.iter().sum::<f32>() - 400.0).abs() < 0.01);
        assert!(table.header_row && table.grid);
        let Piece::Text(_, style) = &table.rows[0].cells[0].paragraphs[0].runs[0] else {
            panic!("text expected")
        };
        assert!(style.bold);
        assert_eq!(table.rows[1].cells[1].paragraphs[0].runs.len(), 0);
    }
}
