//! Extra face bits reach the text style: condense / extend as letter spacing (which the
//! measure counts), double underline, outline and shadow.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, CharRun, Document, Face};
use clarisworks_render::internals::build::run_style;
use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::internals::layout::TextMeasure;
use support::{document, text_frame, TextFrameSpec};

fn doc() -> Document {
    let chunk = b"Hello\0".to_vec();
    parse(&document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])).unwrap()
}

fn run(face: u16, line_face: u16) -> CharRun {
    CharRun {
        start: 0,
        font_id: 0,
        face: Face(face),
        size: 12,
        color: None,
        line_face,
        style: None,
    }
}

#[test]
fn condense_and_extend_move_letters_one_point() {
    let doc = doc();
    assert!(run_style(&doc, &run(0, 0)).letter_spacing.abs() < f32::EPSILON);
    assert!((run_style(&doc, &run(0x20, 0)).letter_spacing + 1.0).abs() < f32::EPSILON);
    assert!((run_style(&doc, &run(0x40, 0)).letter_spacing - 1.0).abs() < f32::EPSILON);
    assert!(run_style(&doc, &run(0x60, 0)).letter_spacing.abs() < f32::EPSILON);
}

#[test]
fn letter_spacing_is_measured() {
    let fonts = FontSet::bundled().expect("fonts");
    let doc = doc();
    let plain = run_style(&doc, &run(0, 0));
    let tight = run_style(&doc, &run(0x20, 0));
    let gap = fonts.advance(&plain, 'a') - fonts.advance(&tight, 'a');
    assert!((gap - 1.0).abs() < 1e-4, "{gap}");
}

#[test]
fn double_underline_outline_and_shadow_faces() {
    let doc = doc();
    let double = run_style(&doc, &run(0x2000, 0));
    assert!(double.underline && double.double_underline);
    let second_word = run_style(&doc, &run(0, 0x2));
    assert!(second_word.underline && second_word.double_underline);
    let struck = run_style(&doc, &run(0, 0x20));
    assert!(struck.strike_through && !struck.underline);
    let hollow = run_style(&doc, &run(0x18, 0));
    assert!(hollow.outline && hollow.shadow);
}
