mod support;

use clarisworks::{parse, Encoding};
use support::tokens::{group_zone, token_blocks, TokenSpec, PICTURE, RECTANGLE, ZONE_OBJECT};
use support::{document, text_frame, TextFrameSpec};

fn frame(zone_id: u16, text_type: u8, text: &'static [u8], tokens: &[TokenSpec]) -> Vec<u8> {
    let mut spec = TextFrameSpec::main(5, vec![text]);
    spec.zone_id = zone_id;
    spec.text_type = text_type;
    if !tokens.is_empty() {
        spec.tokens = token_blocks(5, tokens);
    }
    text_frame(&spec)
}

const FOOTNOTE: u8 = 0x60;
const TEXT_BOX: u8 = 0x80;

#[test]
fn footnotes_get_a_marker_and_their_text_after_the_paragraph() {
    let body = frame(
        1,
        0,
        b"One\x02 two\x02.\rNext\r\0",
        &[TokenSpec::new(3, 0, 4), TokenSpec::new(8, 0, 5)],
    );
    let notes = [
        frame(4, FOOTNOTE, b"\x07 First\0", &[]),
        frame(5, FOOTNOTE, b"\x07 Second\0", &[]),
    ];
    let doc = parse(&document(5, &[body, notes[0].clone(), notes[1].clone()])).unwrap();
    assert_eq!(
        doc.plain_text(Encoding::MacRoman),
        "One[1] two[2].\n[1]  First\n[2]  Second\nNext"
    );
}

#[test]
fn merge_fields_are_shown_by_name_in_guillemets() {
    let body = frame(1, 0, b"Dear \x06:\0", &[TokenSpec::field(5, b"student name")]);
    let doc = parse(&document(5, &[body])).unwrap();
    assert_eq!(
        doc.plain_text(Encoding::MacRoman),
        "Dear \u{ab}student name\u{bb}:"
    );
}

#[test]
fn page_number_fields_and_dates_render_as_nothing() {
    let body = frame(1, 0, b"Page \x06 on \x04\0", &[TokenSpec::new(5, 2, 0)]);
    let doc = parse(&document(5, &[body])).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "Page  on ");
}

fn inline_graphic_text(groups: &[Vec<u8>]) -> String {
    let body = frame(1, 0, b"from \x03 on\0", &[TokenSpec::new(5, 1, 2)]);
    let text_boxes = [
        frame(4, TEXT_BOX, b"Minnesota\0", &[]),
        frame(5, TEXT_BOX, b"Iowa\0", &[]),
    ];
    let mut zones = vec![body];
    zones.extend_from_slice(groups);
    zones.extend_from_slice(&text_boxes);
    parse(&document(5, &zones))
        .unwrap()
        .plain_text(Encoding::MacRoman)
}

#[test]
fn inline_graphics_with_a_picture_bring_in_their_text_boxes() {
    let groups = [
        group_zone(5, 2, &[(ZONE_OBJECT, 3)]),
        group_zone(5, 3, &[(PICTURE, 0), (ZONE_OBJECT, 4)]),
    ];
    // Iowa is shown by no zone: libmwaw sends it after the body (`flushExtra`).
    assert_eq!(inline_graphic_text(&groups), "from Minnesota on\nIowa");
}

#[test]
fn inline_graphics_that_can_be_drawn_whole_show_no_text() {
    let groups = [group_zone(5, 2, &[(RECTANGLE, 0), (ZONE_OBJECT, 4)])];
    assert_eq!(inline_graphic_text(&groups), "from  on\nIowa");
}

#[test]
fn neighbouring_drawable_objects_are_drawn_together_without_text() {
    let objects = [(ZONE_OBJECT, 4), (RECTANGLE, 0), (PICTURE, 0), (ZONE_OBJECT, 5)];
    let groups = [group_zone(5, 2, &objects)];
    assert_eq!(inline_graphic_text(&groups), "from Iowa on");
}

#[test]
fn without_a_body_frames_shown_through_a_token_are_not_repeated() {
    let first = frame(2, TEXT_BOX, b"see \x03\0", &[TokenSpec::new(4, 1, 3)]);
    let inner = frame(3, TEXT_BOX, b"inner\0", &[]);
    let doc = parse(&document(5, &[first, inner])).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "see inner");
}

#[test]
fn a_graphic_token_that_points_at_its_own_frame_does_not_loop() {
    let body = frame(1, 0, b"x\x03\0", &[TokenSpec::new(1, 1, 2)]);
    let group = group_zone(5, 2, &[(PICTURE, 0), (ZONE_OBJECT, 2)]);
    let doc = parse(&document(5, &[body, group])).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "x");
}
