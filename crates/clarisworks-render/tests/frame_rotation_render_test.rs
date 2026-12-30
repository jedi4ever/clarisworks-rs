//! A rotated text frame turns its text (and its fill and border) about the frame's centre,
//! as AppleWorks prints it (public `For Your Information`: 270°, the title runs upward
//! along the left edge; `Newsletter 1`: pull quotes turned by 16°).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::RenderItem;
use clarisworks_render::{build_pages, render_html};
use support::graphics::{graphics_zone, record, record_size, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

fn turned_frame_drawing() -> Vec<u8> {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 0;
    let mut frame = record(5, &RecordSpec::zone_link([10.0, 20.0, 40.0, 220.0], 7, 0));
    let end = record_size(5);
    frame[end - 2..end].copy_from_slice(&270i16.to_be_bytes());
    bytes.extend_from_slice(&graphics_zone(5, 1, &[frame]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"title"));
    bytes
}

#[test]
fn a_rotated_text_frame_turns_its_text_about_the_frame_centre() {
    let pages = build_pages(&parse(&turned_frame_drawing()).unwrap(), Encoding::MacRoman).unwrap();
    let turn = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(block) => block.rotation,
            _ => None,
        })
        .expect("a turned block");
    // Frame 20..220 x 10..40 from the margins (left 54, top 72): centre (174, 97).
    assert!((turn.degrees - 270.0).abs() < 1e-3);
    assert!((turn.centre.0 - 174.0).abs() < 1e-3 && (turn.centre.1 - 97.0).abs() < 1e-3);
}

#[test]
fn html_turns_the_block_with_a_css_transform() {
    let html = render_html(&parse(&turned_frame_drawing()).unwrap(), Encoding::MacRoman).unwrap();
    assert!(
        html.contains("transform-origin:174pt 97pt;transform:rotate(-270deg)"),
        "{html}"
    );
}
