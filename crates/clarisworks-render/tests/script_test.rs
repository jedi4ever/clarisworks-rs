//! Superscript and subscript runs (face bits 0x100–0x800): raised or lowered baselines,
//! smaller text for the 0x400 / 0x800 kinds, and line heights that make room for them.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, CharRun, Document, Encoding, Face};
use clarisworks_render::build_pages;
use clarisworks_render::internals::build::run_style;
use clarisworks_render::model::{RenderItem, TextLine};
use support::{document, text_frame, TextFrameSpec};

fn doc() -> Document {
    let chunk = b"Hello\0".to_vec();
    parse(&document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])).unwrap()
}

fn run(start: u32, face: u16) -> CharRun {
    CharRun {
        start,
        font_id: 0,
        face: Face(face),
        size: 12,
        color: None,
        line_face: 0,
        style: None,
    }
}

#[test]
fn script_bits_raise_lower_and_shrink() {
    let doc = doc();
    let plain = run_style(&doc, &run(0, 0));
    assert!(plain.rise.abs() < f32::EPSILON);
    let up = run_style(&doc, &run(0, 0x100));
    assert_eq!((up.size, up.rise), (12.0, 2.0), "0x100: up a fifth, full size");
    let down = run_style(&doc, &run(0, 0x200));
    assert_eq!((down.size, down.rise), (12.0, -2.0));
    let small_up = run_style(&doc, &run(0, 0x400));
    assert_eq!(
        (small_up.size, small_up.rise),
        (7.0, 4.0),
        "0x400: up a third, 58 %"
    );
    let small_down = run_style(&doc, &run(0, 0x800));
    assert_eq!((small_down.size, small_down.rise), (7.0, -4.0));
}

fn first_line(doc: &Document) -> TextLine {
    let pages = build_pages(doc, Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(block) => block.lines.first().cloned(),
            _ => None,
        })
        .expect("a body line")
}

#[test]
fn a_raised_run_keeps_its_rise_and_makes_the_line_taller() {
    let mut plain = doc();
    plain.text_frames[0].runs = vec![run(0, 0)];
    let mut raised = doc();
    raised.text_frames[0].runs = vec![run(0, 0), run(3, 0x100)];
    let (plain_line, raised_line) = (first_line(&plain), first_line(&raised));
    assert_eq!(raised_line.segments.len(), 2);
    assert!((raised_line.segments[1].style.rise - 2.0).abs() < f32::EPSILON);
    // The line's top stays at the content top: the baseline moves down by the rise.
    assert!((raised_line.baseline - plain_line.baseline - 2.0).abs() < 0.01);
}
