//! The linkable flag of a text zone (ADR 0069): bit 0x04 of the text-type byte marks a frame
//! made while Options > Frame Links was on. Public ClarisWorks 5 files: every frame of a
//! linked chain stores it (`Annual Report`, `Newsletter 1`, `Newsletter 3`: 0x86), lone frames
//! store it or not (0x82), headers and footers never (0x40).

mod support;

use clarisworks::{parse, FramePosition};
use support::layout::{text_zone, FRAME, HEADER};
use support::styles::{document_start, PageSpec};

fn linkable_of(text_type: u8) -> (FramePosition, bool) {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 7, text_type, b"words"));
    let doc = parse(&bytes).unwrap();
    let frame = doc
        .text_frames
        .iter()
        .find(|frame| frame.zone_id == 7)
        .expect("zone 7");
    (frame.position, frame.linkable)
}

#[test]
fn bit_two_of_the_text_type_marks_a_linkable_frame() {
    assert_eq!(linkable_of(FRAME | 0x06), (FramePosition::Frame, true));
    assert_eq!(
        linkable_of(FRAME | 0x0e),
        (FramePosition::Frame, true),
        "Newsletter 4: 0x8e"
    );
}

#[test]
fn plain_frames_and_headers_are_not_linkable() {
    assert_eq!(linkable_of(FRAME | 0x02), (FramePosition::Frame, false));
    assert_eq!(
        linkable_of(FRAME | 0x03),
        (FramePosition::Frame, false),
        "Newsletter 1: 0x83"
    );
    assert_eq!(linkable_of(HEADER), (FramePosition::Header, false));
}
