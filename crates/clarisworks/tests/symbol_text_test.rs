//! Plain text decodes runs in the Symbol font with its character set.

mod support;

use clarisworks::{parse, CharRun, Encoding, Face, FontName};
use support::{document, text_frame, TextFrameSpec};

fn run(start: u32, font_id: u16) -> CharRun {
    CharRun {
        start,
        font_id,
        face: Face(0),
        size: 12,
        color: None,
        line_face: 0,
    }
}

fn font(id: u16, name: &[u8]) -> FontName {
    FontName {
        id,
        script: 2,
        name: name.to_vec(),
    }
}

#[test]
fn symbol_runs_decode_as_greek_and_math() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"x = a-b, caf\x8e\0"]));
    let mut doc = parse(&document(6, &[frame])).unwrap();
    doc.fonts = vec![font(21, b"Helvetica"), font(23, b"Symbol")];
    doc.text_frames[0].runs = vec![run(0, 0), run(4, 1), run(7, 0)];
    assert_eq!(doc.plain_text(Encoding::MacRoman), "x = α−β, café");
}
