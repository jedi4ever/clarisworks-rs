//! Page-number fields in text that flows: the body shows the page each field lands on,
//! the page count and the section numbers in PDF/HTML; Markdown keeps them empty.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, TextSection, Token, TokenKind};
use clarisworks_render::build_pages;
use clarisworks_render::internals::markdown_writer::render_markdown;
use clarisworks_render::model::{RenderItem, RenderPage};
use support::{document, text_frame, TextFrameSpec};

fn token(position: u32, kind: TokenKind) -> Token {
    Token {
        position,
        kind,
        offset: 0,
    }
}

/// Body "one\x0bPage \x06 of \x06 (\x06/\x06)": page number and count on page 2, then the
/// section number and the page in the section.
fn doc() -> Document {
    let mut chunk = b"one\x0bPage \x06 of \x06 (\x06/\x06)".to_vec();
    chunk.push(0);
    let body = text_frame(&TextFrameSpec {
        zone_id: 1,
        text_type: 0,
        ..TextFrameSpec::main(6, vec![&chunk])
    });
    let mut doc = parse(&document(6, &[body])).unwrap();
    doc.text_frames[0].tokens = vec![
        token(9, TokenKind::PageNumber),
        token(14, TokenKind::PageCount),
        token(17, TokenKind::SectionNumber),
        token(19, TokenKind::SectionPageNumber),
    ];
    doc
}

fn texts(page: &RenderPage) -> Vec<String> {
    let mut out = Vec::new();
    for item in &page.items {
        if let RenderItem::TextBlock(block) = item {
            for line in &block.lines {
                out.push(line.segments.iter().map(|s| s.text.as_str()).collect());
            }
        }
    }
    out
}

#[test]
fn body_fields_show_the_page_they_land_on() {
    let pages = build_pages(&doc(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(texts(&pages[0]), ["one"]);
    assert_eq!(texts(&pages[1]), ["Page 2 of 2 (1/2)"]);
}

#[test]
fn page_numbers_start_at_the_documents_start_number() {
    // Format > Document, "Start at page" 0 (the public `Business Plan` stationery).
    let mut doc = doc();
    doc.page = Some(clarisworks::PageSetup {
        first_page_number: Some(0),
        ..doc.page.clone().unwrap_or_else(clarisworks::PageSetup::letter)
    });
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(texts(&pages[1]), ["Page 1 of 2 (1/2)"]);
}

#[test]
fn a_section_page_counts_from_the_sections_stored_first_page() {
    let mut doc = doc();
    doc.text_frames[0].sections = vec![TextSection {
        first_page: 1,
        columns: 1,
        ..TextSection::default()
    }];
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(texts(&pages[1]), ["Page 2 of 2 (1/1)"]);
}

#[test]
fn a_field_takes_the_width_of_its_number() {
    let pages = build_pages(&doc(), Encoding::MacRoman).unwrap();
    let RenderItem::TextBlock(block) = &pages[1].items[0] else {
        panic!("body text first");
    };
    let segments = &block.lines[0].segments;
    let number = segments
        .iter()
        .find(|s| s.text == "2")
        .expect("page number segment");
    let next = segments.iter().find(|s| s.x > number.x).expect("text after it");
    assert!(number.width > 0.0 && number.x + number.width <= next.x + 0.01);
}

#[test]
fn markdown_keeps_page_fields_empty() {
    let markdown = render_markdown(&doc(), Encoding::MacRoman);
    assert!(markdown.contains("Page  of  (/)"), "{markdown}");
}
