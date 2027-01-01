use super::*;
use crate::docx::model::{Block, Piece};
use crate::test_doc::{body_document, database_document, empty_document, field, sheet_document, DRAWING};
use clarisworks::{CellFormat, CellValue, FieldKind};
use clarisworks_render::model::{PageSize, Rect};

#[test]
fn each_kind_takes_its_route() {
    let options = OfficeOptions::default();
    let body = docx_model(&body_document(b"Hello\rWorld", Vec::new()), &options).unwrap();
    assert_eq!(body.sections.len(), 1);
    assert_eq!(body.sections[0].blocks.len(), 2, "two paragraphs flow: {body:#?}");
    let drawing = docx_model(&empty_document(DRAWING), &options).unwrap();
    assert!(!drawing.sections.is_empty() && drawing.sections.iter().all(|s| s.new_page));
    let database = database_document(
        vec![field("Name", FieldKind::Text)],
        vec![vec![CellValue::Text(b"Ann".to_vec())]],
    );
    let table = docx_model(&database, &options).unwrap();
    assert!(matches!(table.sections[0].blocks[0], Block::Table(_)));
    let sheet = sheet_document(vec![crate::test_doc::number(0, 0, 1.0, CellFormat::default())]);
    let pages = docx_model(&sheet, &options).unwrap();
    assert!(pages.sections[0]
        .blocks
        .iter()
        .any(|b| matches!(b, Block::Table(_))));
}

#[test]
fn properties_come_from_the_summary_and_the_moment() {
    let mut doc = body_document(b"x", Vec::new());
    doc.summary = Some(clarisworks::DocumentSummary {
        title: b"Title".to_vec(),
        author: b"Me".to_vec(),
        ..clarisworks::DocumentSummary::default()
    });
    let now = clarisworks_render::ConversionTime {
        year: 2026,
        month: 1,
        day: 2,
        hour: 3,
        minute: 4,
        second: 5,
    };
    let model = docx_model(&doc, &OfficeOptions::default().now(now)).unwrap();
    assert_eq!(model.properties.title, "Title");
    assert_eq!(model.properties.creator, "Me");
    assert_eq!(model.properties.created.as_deref(), Some("2026-01-02T03:04:05Z"));
    let Block::Paragraph(para) = &model.sections[0].blocks[0] else {
        panic!()
    };
    assert!(matches!(&para.runs[0], Piece::Text(text, _) if text == "x"));
}

#[test]
fn the_page_spec_puts_margins_around_the_content() {
    let geometry = PageGeometry {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        paper: PageSize {
            width: 612.0,
            height: 792.0,
        },
        content: Rect {
            x: 54.0,
            y: 72.0,
            width: 500.0,
            height: 640.0,
        },
    };
    let spec = page_spec(&geometry);
    assert!((spec.left - 54.0).abs() < 1e-3 && (spec.right - 58.0).abs() < 1e-3);
    assert!((spec.bottom - 80.0).abs() < 1e-3 && (spec.header - 36.0).abs() < 1e-3);
    assert!((spec.footer - 46.0).abs() < 1e-3);
}
