use super::*;
use crate::build::{geometry, page_spec};
use crate::test_doc::{body_document, frame};
use clarisworks::{FramePosition, Margins, PageSetup, StoredColumn, TextSection};

/// Writing an Essay (public stationery): the `DocInfo` names no footer, the body's section
/// names footer zone 5, which our PDF prints on every page.
fn essay() -> clarisworks::Document {
    let mut doc = body_document(b"Body text", Vec::new());
    doc.text_frames[0].sections.push(TextSection {
        header_footer: [0, 0, 5, 0],
        ..TextSection::default()
    });
    doc.text_frames.push(frame(
        5,
        FramePosition::Footer,
        b"How to Write an Essay",
        Vec::new(),
    ));
    doc.page = Some(PageSetup {
        width_pt: 612.0,
        height_pt: 792.0,
        margins: Margins {
            top: 72.0,
            left: 72.0,
            bottom: 72.0,
            right: 72.0,
        },
        header_zone: None,
        footer_zone: None,
        pages_across: Some(1),
        pages_down: Some(8),
        print: None,
        margins_again: None,
        date_format: None,
        first_page_number: None,
    });
    doc
}

#[test]
fn a_footer_only_the_sections_name_is_the_documents_footer() {
    let doc = essay();
    let running = running_frames(&doc, 3);
    assert!(running.header.is_none());
    assert_eq!(running.footer.map(|f| f.zone_id), Some(5));
    assert!(!running.title_page);
}

#[test]
fn a_title_page_section_keeps_its_first_page_bare() {
    let mut doc = essay();
    doc.text_frames[0].sections[0].has_title_page = true;
    let running = running_frames(&doc, 3);
    assert_eq!(running.footer.map(|f| f.zone_id), Some(5));
    assert!(running.title_page);
    let single = running_frames(&doc, 1);
    assert!(
        single.footer.is_none() && !single.title_page,
        "the only page is bare"
    );
}

#[test]
fn without_sections_the_document_frames_stay() {
    let mut doc = body_document(b"Body", Vec::new());
    doc.text_frames
        .push(frame(4, FramePosition::Header, b"Head", Vec::new()));
    let running = running_frames(&doc, 2);
    assert_eq!(running.header.map(|f| f.zone_id), Some(4));
    assert!(running.footer.is_none() && !running.title_page);
}

#[test]
fn a_stored_footer_ends_at_the_text_areas_bottom_as_our_pdf_prints_it() {
    // Letterhead 2 (public stationery): a 14-point footer frame printed from y 742 to 756
    // inside the 36-point bottom margin's text area, not in the margin.
    let mut doc = essay();
    doc.text_frames[1].stored_columns.push(StoredColumn {
        first_char: 0,
        width: 468,
        height: 14,
        line_count: 1,
        used_height: 14,
        order: 0,
    });
    let geometry = geometry(&doc);
    let mut page = page_spec(&geometry);
    let before = page;
    place_running(&doc, &running_frames(&doc, 2), &geometry, &mut page);
    assert!((page.footer - 72.0).abs() < 0.01, "{page:?}");
    assert!(
        (page.header - before.header).abs() < f32::EPSILON,
        "no header: unchanged"
    );
    let mut unstored = page_spec(&geometry);
    place_running(&essay(), &running_frames(&essay(), 2), &geometry, &mut unstored);
    assert!(
        (unstored.footer - before.footer).abs() < f32::EPSILON,
        "no stored box: unchanged"
    );
}
