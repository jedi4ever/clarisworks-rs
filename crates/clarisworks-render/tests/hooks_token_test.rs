//! The token hook: footnote marks, merge fields and page numbers in the rendered text.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, Token, TokenKind};
use clarisworks_render::build_pages;
use clarisworks_render::internals::build::hooks::{token_text, PageNumbers};
use clarisworks_render::internals::build::FlowBlock;
use clarisworks_render::model::{RenderItem, RenderPage};
use support::styles::{document_start, PageSpec};
use support::{document, text_frame, TextFrameSpec};

fn frame(zone_id: u16, text_type: u8, text: &[u8]) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    text_frame(&TextFrameSpec {
        zone_id,
        text_type,
        ..TextFrameSpec::main(6, vec![&chunk])
    })
}

fn token(position: u32, kind: TokenKind) -> Token {
    Token {
        position,
        kind,
        offset: 0,
    }
}

/// Body "See\x02 and\x02.\x06 «\x03»" with two footnotes (zones 7, 8), a page number and a
/// merge field; footnote frames "First note", "Second note"; footer "Page \x06 of \x06".
fn doc() -> Document {
    let mut doc = parse(&document(
        6,
        &[
            frame(1, 0, b"See\x02 and\x02.\x06 \x03"),
            frame(7, 0x60, b"First note"),
            frame(8, 0x60, b"Second note"),
            frame(9, 0x40, b"Page \x06 of \x06"),
        ],
    ))
    .unwrap();
    doc.text_frames[0].tokens = vec![
        token(3, TokenKind::Footnote { zone_id: 7 }),
        token(8, TokenKind::Footnote { zone_id: 8 }),
        token(10, TokenKind::PageNumber),
        token(
            12,
            TokenKind::Field {
                name: b"Name".to_vec(),
            },
        ),
    ];
    doc.text_frames[3].tokens = vec![token(5, TokenKind::PageNumber), token(10, TokenKind::PageCount)];
    doc
}

#[test]
fn footnote_marks_count_up_and_fields_show_their_name() {
    let doc = doc();
    let body = &doc.text_frames[0];
    assert_eq!(
        token_text(&doc, body, 3, 2, Encoding::MacRoman, None).as_deref(),
        Some("[1]")
    );
    assert_eq!(
        token_text(&doc, body, 8, 2, Encoding::MacRoman, None).as_deref(),
        Some("[2]")
    );
    assert_eq!(
        token_text(&doc, body, 12, 3, Encoding::MacRoman, None).as_deref(),
        Some("\u{ab}Name\u{bb}")
    );
    assert_eq!(
        token_text(&doc, body, 10, 6, Encoding::MacRoman, None),
        None,
        "page unknown while flowing"
    );
    let pages = Some(PageNumbers { page: 2, count: 5 });
    assert_eq!(
        token_text(&doc, body, 10, 6, Encoding::MacRoman, pages).as_deref(),
        Some("2")
    );
    assert_eq!(
        token_text(&doc, body, 0, 1, Encoding::MacRoman, pages),
        None,
        "no token here"
    );
}

#[test]
fn notes_start_with_their_mark() {
    let doc = doc();
    let flow = clarisworks_render::internals::build::reading_order(&doc, Encoding::MacRoman);
    let notes = flow
        .blocks
        .iter()
        .find_map(|b| match b {
            FlowBlock::Notes(notes) => Some(notes),
            _ => None,
        })
        .expect("notes");
    let first: String = notes[0][0].runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(first, "[1] First note");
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
fn footers_number_their_pages() {
    let mut doc = doc();
    doc.text_frames[0].text.splice(0..0, b"x\x0b".iter().copied());
    for t in &mut doc.text_frames[0].tokens {
        t.position += 2;
    }
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert!(
        texts(&pages[0]).contains(&"Page 1 of 2".to_string()),
        "{:?}",
        texts(&pages[0])
    );
    assert!(texts(&pages[1]).contains(&"Page 2 of 2".to_string()));
    let body = "See[1] and[2].2 \u{ab}Name\u{bb}".to_string();
    assert!(texts(&pages[1]).contains(&body), "the body field shows its page");
}

#[test]
fn a_section_number_counts_the_sections_up_to_it() {
    let mut doc = doc();
    doc.text_frames[0].tokens.push(token(1, TokenKind::SectionNumber));
    let pages = Some(PageNumbers { page: 1, count: 1 });
    let body = &doc.text_frames[0];
    assert_eq!(
        token_text(&doc, body, 1, 6, Encoding::MacRoman, pages).as_deref(),
        Some("1")
    );
}

#[test]
fn page_fields_flow_with_a_stored_page_setup_too() {
    let mut doc = doc();
    doc.page = parse(&document_start(&PageSpec::letter(6))).unwrap().page;
    assert!(doc.page.is_some());
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(
        texts(&pages[0]).contains(&"Page 1 of 1".to_string()),
        "{:?}",
        texts(&pages[0])
    );
}
