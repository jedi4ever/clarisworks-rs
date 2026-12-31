//! A word-processing page is cut to the printer's imageable area when its margins reach
//! outside it, as AppleWorks prints public teacurran `alice_90%` (zero side margins, text cut
//! 20 points in; ADR 0070).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, Frame, Margins, PageSetup, PrintRecord};
use clarisworks_render::build_pages;
use clarisworks_render::model::Rect;
use support::{document, text_frame, TextFrameSpec};

/// A 680 x 880 page (`alice_90%`'s logical sheet) whose record keeps 20 points clear on each
/// side and 44 at the bottom.
fn doc(left_margin: f32) -> Document {
    let chunk = b"Hello\0".to_vec();
    let mut doc = parse(&document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])).unwrap();
    doc.page = Some(PageSetup {
        width_pt: 680.0,
        height_pt: 880.0,
        margins: Margins {
            top: 80.0,
            left: left_margin,
            bottom: 80.0,
            right: left_margin,
        },
        header_zone: None,
        footer_zone: None,
        pages_across: None,
        pages_down: None,
        print: Some(PrintRecord {
            vertical_dpi: 72,
            horizontal_dpi: 72,
            page: Frame {
                top: 0,
                left: 0,
                bottom: 816,
                right: 640,
            },
            paper: Frame {
                top: -20,
                left: -20,
                bottom: 860,
                right: 660,
            },
            sheet: None,
        }),
        margins_again: None,
        date_format: None,
        first_page_number: None,
    });
    doc
}

#[test]
fn margins_outside_the_imageable_area_cut_the_page_there() {
    let pages = build_pages(&doc(0.0), Encoding::MacRoman).unwrap();
    assert_eq!(
        pages[0].clip,
        Some(Rect {
            x: 20.0,
            y: 20.0,
            width: 640.0,
            height: 816.0
        })
    );
}

#[test]
fn margins_inside_the_imageable_area_leave_the_page_whole() {
    let pages = build_pages(&doc(72.0), Encoding::MacRoman).unwrap();
    assert_eq!(pages[0].clip, None);
}

#[test]
fn a_page_without_a_print_record_is_not_cut() {
    let mut doc = doc(0.0);
    doc.page.as_mut().unwrap().print = None;
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages[0].clip, None);
}
