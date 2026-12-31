//! Line heights of underlined, outlined and shadowed text (ADR 0070): AppleWorks 6 prints an
//! underlined line a point deeper, an outlined one a point taller and deeper, a shadowed one a
//! point taller and two deeper (synthetic documents in Times New Roman, Arial, Helvetica,
//! Times, Geneva, Palatino and Courier at 9 to 24 points, `tools/emulator/underline_specs.py`).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, CharRun, Document, Encoding, Face};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use support::{document, text_frame, TextFrameSpec};

fn doc(first_face: u16) -> Document {
    let chunk = b"Hello\rWorld\rAgain\0".to_vec();
    let mut doc = parse(&document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])).unwrap();
    doc.text_frames[0].runs = vec![run(0, first_face), run(6, 0)];
    doc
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

/// Baselines of the three lines.
fn baselines(doc: &Document) -> Vec<f32> {
    let pages = build_pages(doc, Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block.lines.iter().map(|l| l.baseline).collect()),
            _ => None,
        })
        .expect("a body block")
}

/// (first baseline, step to the second line) of a first line in `face`, less the plain one's.
fn extra(face: u16) -> (f32, f32) {
    let plain = baselines(&doc(0));
    let styled = baselines(&doc(face));
    assert!(
        (styled[2] - styled[1] - (plain[2] - plain[1])).abs() < 0.01,
        "third line steps as usual"
    );
    (
        styled[0] - plain[0],
        (styled[1] - styled[0]) - (plain[1] - plain[0]),
    )
}

#[test]
fn an_underlined_line_is_a_point_deeper() {
    assert_eq!(extra(0x04), (0.0, 1.0));
}

#[test]
fn an_outlined_line_is_a_point_taller_and_a_point_deeper() {
    assert_eq!(extra(0x08), (1.0, 1.0));
}

#[test]
fn a_shadowed_line_is_a_point_taller_and_two_deeper() {
    assert_eq!(extra(0x10), (1.0, 2.0));
}

#[test]
fn faces_together_add_their_depths_but_not_their_heights() {
    // AppleWorks 6, four families at 9 to 24 points: underline + outline 2 below, underline
    // + shadow 3, outline + shadow 3, all three 4; one above whenever outline or shadow is on.
    assert_eq!(extra(0x04 | 0x08), (1.0, 2.0));
    assert_eq!(extra(0x04 | 0x10), (1.0, 3.0));
    assert_eq!(extra(0x08 | 0x10), (1.0, 3.0));
    assert_eq!(extra(0x04 | 0x08 | 0x10), (1.0, 4.0));
}
