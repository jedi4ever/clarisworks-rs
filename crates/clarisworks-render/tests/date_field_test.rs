//! Date (0x04) and time (0x05) fields: empty in plain text, the conversion moment in the
//! PDF and HTML when the caller gives one (`RenderOptions::now`).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding};
use clarisworks_render::model::{RenderItem, RenderPage};
use clarisworks_render::{build_pages_with_options, render_html_with, ConversionTime, RenderOptions};
use support::{document, text_frame, TextFrameSpec};

fn doc() -> Document {
    let chunk = b"Printed \x04 at \x05.\0".to_vec();
    parse(&document(5, &[text_frame(&TextFrameSpec::main(5, vec![&chunk]))])).unwrap()
}

fn fixed() -> RenderOptions {
    RenderOptions {
        now: Some(ConversionTime {
            year: 2026,
            month: 7,
            day: 3,
            hour: 9,
            minute: 5,
            second: 7,
        }),
        ..RenderOptions::default()
    }
}

fn page_text(pages: &[RenderPage]) -> String {
    let mut out = String::new();
    for item in pages.iter().flat_map(|p| &p.items) {
        if let RenderItem::TextBlock(block) = item {
            for segment in block.lines.iter().flat_map(|l| &l.segments) {
                out.push_str(&segment.text);
            }
        }
    }
    out
}

#[test]
fn plain_text_leaves_the_fields_empty() {
    assert_eq!(doc().plain_text(Encoding::MacRoman).trim_end(), "Printed  at .");
}

#[test]
fn pdf_pages_show_the_given_conversion_date_and_time() {
    let pages = build_pages_with_options(&doc(), Encoding::MacRoman, &fixed()).unwrap();
    assert_eq!(page_text(&pages), "Printed 3-7-2026 at 09:05.");
}

#[test]
fn html_shows_them_too() {
    let html = render_html_with(&doc(), Encoding::MacRoman, &fixed()).unwrap();
    assert!(html.contains("3-7-2026") && html.contains("09:05"), "{html}");
}

#[test]
fn without_a_clock_the_fields_stay_empty() {
    let pages = build_pages_with_options(&doc(), Encoding::MacRoman, &RenderOptions::default()).unwrap();
    assert_eq!(page_text(&pages), "Printed  at .");
}
