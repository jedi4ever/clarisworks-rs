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
        span: 1,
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

#[test]
fn a_cell_spanning_columns_is_as_wide_as_them() {
    let table_model = Table {
        columns: vec![40.0, 100.0, 60.0],
        rows: vec![Row {
            height: Some(14.0),
            cells: vec![
                Cell {
                    span: 2,
                    ..text_cell("Paul Brandfeldt")
                },
                text_cell("x"),
            ],
        }],
        ..Table::default()
    };
    let mut xml = Xml::fragment();
    table(&mut xml, &table_model, &mut PartContext::new(Vec::new(), 1));
    let xml = xml.finish();
    assert!(
        xml.contains("<w:tcW w:w=\"2800\" w:type=\"dxa\"/><w:gridSpan w:val=\"2\"/>"),
        "{xml}"
    );
    assert!(xml.contains("<w:tcW w:w=\"1200\" w:type=\"dxa\"/>"), "{xml}");
    assert_eq!(xml.matches("<w:tc>").count(), 2);
}
