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
        let mut column = 0;
        for cell in &row.cells {
            let span = cell.span.max(1);
            let width = match table.columns.get(column..column + span) {
                Some(widths) => widths.iter().sum(),
                None => 72.0,
            };
            column += span;
            xml.open("w:tc", &[]).open("w:tcPr", &[]);
            xml.empty("w:tcW", &[("w:w", &twips(width)), ("w:type", "dxa")]);
            if span > 1 {
                xml.empty("w:gridSpan", &[("w:val", &span.to_string())]);
            }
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
#[path = "table_xml_test.rs"]
mod tests;
