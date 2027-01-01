//! Tables: fixed column widths, rows with exact heights when known, cell fills, single grid
//! lines, a repeating header row, and floating tables at a page position (sheet frames).

use super::context::PartContext;
use super::model::{Para, Table};
use super::para_xml::paragraph;
use crate::units::{hex, twips};
use crate::xml::Xml;

/// Writes `table`.
pub fn table(xml: &mut Xml, table: &Table, context: &mut PartContext) {
    xml.open("w:tbl", &[]);
    xml.open("w:tblPr", &[]);
    if let Some((x, y)) = table.position {
        xml.empty(
            "w:tblpPr",
            &[
                ("w:leftFromText", "0"),
                ("w:rightFromText", "0"),
                ("w:vertAnchor", "page"),
                ("w:horzAnchor", "page"),
                ("w:tblpX", &twips(x)),
                ("w:tblpY", &twips(y)),
            ],
        );
        xml.empty("w:tblOverlap", &[("w:val", "overlap")]);
    }
    let total: f32 = table.columns.iter().sum();
    xml.empty("w:tblW", &[("w:w", &twips(total)), ("w:type", "dxa")]);
    if table.grid {
        xml.open("w:tblBorders", &[]);
        for side in ["w:top", "w:left", "w:bottom", "w:right", "w:insideH", "w:insideV"] {
            xml.empty(
                side,
                &[
                    ("w:val", "single"),
                    ("w:sz", "4"),
                    ("w:space", "0"),
                    ("w:color", "000000"),
                ],
            );
        }
        xml.close();
    }
    xml.empty("w:tblLayout", &[("w:type", "fixed")]);
    xml.open("w:tblCellMar", &[]);
    for side in ["w:top", "w:left", "w:bottom", "w:right"] {
        let width = if side == "w:left" || side == "w:right" {
            "29"
        } else {
            "0"
        };
        xml.empty(side, &[("w:w", width), ("w:type", "dxa")]);
    }
    xml.close().close();
    xml.open("w:tblGrid", &[]);
    for width in &table.columns {
        xml.empty("w:gridCol", &[("w:w", &twips(*width))]);
    }
    xml.close();
    for (index, row) in table.rows.iter().enumerate() {
        xml.open("w:tr", &[]).open("w:trPr", &[]);
        if let Some(height) = row.height {
            xml.empty("w:trHeight", &[("w:val", &twips(height)), ("w:hRule", "exact")]);
        }
        if index == 0 && table.header_row {
            xml.empty("w:tblHeader", &[]);
        }
        xml.close();
        for (column, cell) in row.cells.iter().enumerate() {
            let width = table.columns.get(column).copied().unwrap_or(72.0);
            xml.open("w:tc", &[]).open("w:tcPr", &[]);
            xml.empty("w:tcW", &[("w:w", &twips(width)), ("w:type", "dxa")]);
            if let Some(fill) = cell.fill {
                xml.empty(
                    "w:shd",
                    &[("w:val", "clear"), ("w:color", "auto"), ("w:fill", &hex(fill))],
                );
            }
            xml.close();
            for para in &cell.paragraphs {
                paragraph(xml, para, context, None);
            }
            if cell.paragraphs.is_empty() {
                paragraph(xml, &Para::default(), context, None);
            }
            xml.close();
        }
        xml.close();
    }
    xml.close();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::docx::model::{Cell, Piece, Row};
    use clarisworks_render::style::{Rgb, TextStyle};

    fn text_cell(text: &str) -> Cell {
        Cell {
            paragraphs: vec![Para {
                runs: vec![Piece::Text(text.into(), TextStyle::default())],
                ..Para::default()
            }],
            fill: None,
        }
    }

    #[test]
    fn a_table_in_the_text_with_grid_widths_and_a_header_row() {
        let table_model = Table {
            columns: vec![100.0, 150.0],
            rows: vec![
                Row {
                    height: Some(18.0),
                    cells: vec![text_cell("Name"), text_cell("Value")],
                },
                Row {
                    height: None,
                    cells: vec![
                        Cell {
                            fill: Some(Rgb::WHITE),
                            ..text_cell("a")
                        },
                        Cell::default(),
                    ],
                },
            ],
            grid: true,
            position: None,
            header_row: true,
        };
        let mut xml = Xml::fragment();
        table(&mut xml, &table_model, &mut PartContext::new(Vec::new(), 1));
        let xml = xml.finish();
        assert!(xml.contains("<w:tblW w:w=\"5000\" w:type=\"dxa\"/>"), "{xml}");
        assert!(
            xml.contains("<w:gridCol w:w=\"2000\"/><w:gridCol w:w=\"3000\"/>"),
            "{xml}"
        );
        assert!(
            xml.contains("<w:trHeight w:val=\"360\" w:hRule=\"exact\"/><w:tblHeader/>"),
            "{xml}"
        );
        assert!(xml.contains("w:fill=\"FFFFFF\""), "{xml}");
        assert!(xml.contains("<w:insideV w:val=\"single\""), "{xml}");
        assert_eq!(xml.matches("<w:tc>").count(), 4);
        assert!(!xml.contains("tblpPr"));
    }

    #[test]
    fn a_floating_table_sits_at_its_page_position() {
        let table_model = Table {
            columns: vec![72.0],
            rows: vec![Row::default()],
            position: Some((36.0, 100.0)),
            ..Table::default()
        };
        let mut xml = Xml::fragment();
        table(&mut xml, &table_model, &mut PartContext::new(Vec::new(), 1));
        let xml = xml.finish();
        assert!(xml.contains("w:tblpX=\"720\" w:tblpY=\"2000\""), "{xml}");
        assert!(!xml.contains("tblBorders"));
    }
}
