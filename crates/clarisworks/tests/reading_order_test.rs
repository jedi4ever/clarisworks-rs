mod support;

use clarisworks::{parse, Encoding};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::header;
use support::layout::{text_zone, text_zone_with_tokens, FOOTNOTE, FRAME};
use support::tokens::TokenSpec;

const WP: u8 = 1;
const DRAWING: u8 = 0;

fn file(kind: u8, parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header(5, kind, 512);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn words(bytes: &[u8]) -> Vec<String> {
    let text = parse(bytes).unwrap().plain_text(Encoding::MacRoman);
    text.split_whitespace().map(str::to_string).collect()
}

fn link(zone_id: u16, top: f32) -> Vec<u8> {
    record(
        5,
        &RecordSpec::zone_link([top, 10.0, top + 20.0, 100.0], zone_id, 0),
    )
}

#[test]
fn page_frames_come_before_the_body_text() {
    let body = text_zone(5, 1, 0, b"body");
    let frame = text_zone(5, 7, FRAME, b"box");
    let page = graphics_zone(5, 2, &[link(7, 10.0)]);
    assert_eq!(words(&file(WP, &[body, page, frame])), ["box", "body"]);
}

#[test]
fn a_group_of_frames_on_one_page_becomes_a_picture_without_text() {
    let main = graphics_zone(5, 1, &[link(3, 10.0), link(9, 50.0)]);
    let group = graphics_zone(5, 3, &[link(4, 0.0), link(5, 30.0)]);
    let texts = [(4, b"hidden" as &[u8]), (5, b"too"), (9, b"shown")];
    let mut parts = vec![main, group];
    parts.extend(texts.iter().map(|(id, text)| text_zone(5, *id, FRAME, text)));
    assert_eq!(words(&file(DRAWING, &parts)), ["shown"]);
}

#[test]
fn footnotes_are_marked_and_follow_their_paragraph() {
    let body = text_zone_with_tokens(5, 1, 0, b"one two\rthree", &[TokenSpec::new(3, 0, 6)]);
    let note = text_zone(5, 6, FOOTNOTE, b"note");
    assert_eq!(
        words(&file(WP, &[body, note])),
        ["one[1]", "two", "[1]", "note", "three"]
    );
}

#[test]
fn cyclic_group_links_do_not_loop() {
    let a = graphics_zone(5, 2, &[link(3, 0.0), link(8, 40.0)]);
    let b = graphics_zone(5, 3, &[link(2, 0.0)]);
    let text = text_zone(5, 8, FRAME, b"text");
    let bytes = file(DRAWING, &[a, b, text]);
    assert_eq!(words(&bytes), ["text"]);
    for len in (0..bytes.len()).step_by(7) {
        if let Ok(doc) = parse(&bytes[..len]) {
            let _ = doc.plain_text(Encoding::MacRoman);
        }
    }
}
