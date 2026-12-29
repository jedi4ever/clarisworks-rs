//! Footnotes at the bottom of the page of their mark, under a short rule.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, Token, TokenKind};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage, ShapeGeometry};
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

/// Body "one\x0bSee\x02 and\x02." (marks on page 2) with notes in zones 7 and 8.
fn doc() -> Document {
    let mut doc = parse(&document(
        6,
        &[
            frame(1, 0, b"one\x0bSee\x02 and\x02."),
            frame(7, 0x60, b"First note"),
            frame(8, 0x60, b"Second note"),
        ],
    ))
    .unwrap();
    let token = |position, zone_id| Token {
        position,
        kind: TokenKind::Footnote { zone_id },
        offset: 0,
    };
    doc.text_frames[0].tokens = vec![token(7, 7), token(12, 8)];
    doc
}

/// Every text line of the page with its baseline.
fn lines(page: &RenderPage) -> Vec<(String, f32)> {
    let mut out = Vec::new();
    for item in &page.items {
        if let RenderItem::TextBlock(block) = item {
            for line in &block.lines {
                let text = line.segments.iter().map(|s| s.text.as_str()).collect();
                out.push((text, line.baseline));
            }
        }
    }
    out
}

fn rules(page: &RenderPage) -> usize {
    page.items
        .iter()
        .filter(
            |item| matches!(item, RenderItem::Shape(s) if matches!(s.geometry, ShapeGeometry::Line { .. })),
        )
        .count()
}

#[test]
fn notes_sit_at_the_bottom_of_their_marks_page() {
    let pages = build_pages(&doc(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    let first: Vec<String> = lines(&pages[0]).into_iter().map(|(t, _)| t).collect();
    assert_eq!(first, ["one"], "no note on the page without marks");
    assert_eq!(rules(&pages[0]), 0);
    let second = lines(&pages[1]);
    let texts: Vec<&str> = second.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(texts, ["See[1] and[2].", "[1] First note", "[2] Second note"]);
    assert_eq!(rules(&pages[1]), 1);
    // The notes end at the bottom of the body area (US Letter, 1-inch margins: 720).
    assert!(second[2].1 > 700.0 && second[2].1 < 720.0, "{second:?}");
    assert!(second[0].1 < 100.0);
}

#[test]
fn a_mark_without_a_note_frame_shows_nothing_at_the_bottom() {
    let mut doc = doc();
    doc.text_frames.truncate(1);
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(rules(&pages[1]), 0);
}
