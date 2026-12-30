//! Presentations render one page per slide, the master underneath, clipped to the slide
//! area; notes pages only on request; Markdown is a heading per slide
//! (`docs/format/presentations.md`, ADR 0059).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::RenderItem;
use clarisworks_render::{build_pages, build_pages_with_options, render_markdown, RenderOptions};
use support::presentation::{presentation, SlideSpec};

fn two_slides() -> Vec<u8> {
    presentation(&[
        SlideSpec {
            name: "Dragonflies",
            texts: vec![b"Dragonflies", b"Fact one\rFact two"],
            notes: b"first notes",
        },
        SlideSpec {
            name: "",
            texts: vec![b"Lizards"],
            notes: b"",
        },
    ])
}

fn page_text(items: &[RenderItem]) -> String {
    let mut out = String::new();
    for item in items {
        if let RenderItem::TextBlock(block) = item {
            for line in &block.lines {
                for segment in &line.segments {
                    out.push_str(&segment.text);
                }
                out.push('\n');
            }
        }
    }
    out
}

#[test]
fn one_clipped_page_per_slide_and_no_text_flowed_after_them() {
    let doc = parse(&two_slides()).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert!(
        pages.iter().all(|p| p.clip.is_some()),
        "slides print inside their area"
    );
    let first = page_text(&pages[0].items);
    assert!(first.contains("Dragonflies") && first.contains("Fact two"));
    assert!(!first.contains("Master title") && !first.contains("first notes"));
    assert!(page_text(&pages[1].items).contains("Lizards"));
    let shapes = |page: usize| {
        pages[page]
            .items
            .iter()
            .filter(|i| matches!(i, RenderItem::Shape(_)))
            .count()
    };
    assert!(
        shapes(0) >= 1 && shapes(1) >= 1,
        "the master background on every slide"
    );
}

#[test]
fn notes_pages_are_a_render_option() {
    let doc = parse(&two_slides()).unwrap();
    let options = RenderOptions::default().slide_notes(true);
    let pages = build_pages_with_options(&doc, Encoding::MacRoman, &options).unwrap();
    assert_eq!(pages.len(), 4);
    assert!(page_text(&pages[1].items).contains("first notes"));
    assert!(!page_text(&pages[1].items).contains("Dragonflies"));
}

#[test]
fn markdown_has_a_heading_per_slide_with_its_text_and_notes() {
    let markdown = render_markdown(&parse(&two_slides()).unwrap(), Encoding::MacRoman);
    let expected = "## Slide 1: Dragonflies\n\nDragonflies\n\nFact one\n\nFact two\n\n*Notes:*\n\n\
first notes\n\n## Slide 2\n\nLizards\n";
    assert_eq!(markdown, expected);
}
