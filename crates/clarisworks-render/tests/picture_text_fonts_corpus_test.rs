//! Text inside a QuickDraw picture (ADR 0068) whose fonts the picture does not name: the
//! classic font numbers pick their families, others the default; a picture whose frame has
//! no width draws no text. Public `Family and Friends List` with its notes picture swapped
//! for synthetic ones (`make corpus`; skipped when absent).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, pict_text, Document, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use clarisworks_render::style::{FontFamily, TextStyle};
use support::pict::{long_text, op, pict_v2_ops};

fn family_and_friends() -> Option<Document> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Family and Friends List");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return None;
    };
    Some(parse(&bytes).expect("parse"))
}

/// The document's picture of text.
fn notes(doc: &mut Document) -> &mut clarisworks::Picture {
    doc.pictures
        .iter_mut()
        .find(|p| pict_text(&p.data).is_some())
        .expect("the notes picture")
}

/// The text segments of page 1: (text, style).
fn segments(doc: &Document) -> Vec<(String, TextStyle)> {
    let pages = build_pages(doc, Encoding::MacRoman).expect("pages");
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| block.lines.iter().flat_map(|line| line.segments.iter()))
        .map(|s| (s.text.clone(), s.style))
        .collect()
}

#[test]
fn font_numbers_without_a_name_pick_the_classic_families() {
    let Some(mut doc) = family_and_friends() else {
        return;
    };
    let picture = notes(&mut doc);
    let (left, top) = (picture.frame.left, picture.frame.top);
    let mut ops = Vec::new();
    for (font, text) in [
        (4i16, &b"in Monaco"[..]),
        (3, b"in Geneva"),
        (300, b"in font 300"),
        (-2, b"in font -2"),
    ] {
        ops.extend(op(0x0003, &font.to_be_bytes()));
        ops.extend(long_text(left + 10, top + 20 + 12 * font.clamp(0, 9), text));
    }
    picture.data = pict_v2_ops(&ops);
    let found = segments(&doc);
    let family = |text: &str| {
        let (_, style) = found
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("{text} prints: {found:?}"));
        (style.family, style.size)
    };
    assert_eq!(family("in Monaco").0, FontFamily::Mono);
    assert_eq!(family("in Geneva").0, FontFamily::Sans);
    // No size opcode: 12 points, scaled with the picture.
    assert!(family("in Geneva").1 > 1.0);
    assert_eq!(family("in font 300").0, TextStyle::default().family);
    assert_eq!(family("in font -2").0, TextStyle::default().family);
}

#[test]
fn a_picture_frame_without_width_draws_no_text() {
    let Some(mut doc) = family_and_friends() else {
        return;
    };
    let picture = notes(&mut doc);
    picture.frame.right = picture.frame.left;
    assert!(!segments(&doc)
        .iter()
        .any(|(t, _)| t.starts_with("Notes on this File")));
    // Nor one wider or taller than QuickDraw's coordinates reach.
    for (left, right, top, bottom) in [(-32000, 32000, 0, 100), (0, 100, -32000, 32000)] {
        let picture = notes(&mut doc);
        picture.frame = clarisworks::Frame {
            top,
            left,
            bottom,
            right,
        };
        assert!(!segments(&doc)
            .iter()
            .any(|(t, _)| t.starts_with("Notes on this File")));
    }
}
