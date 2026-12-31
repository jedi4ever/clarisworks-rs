//! Plain text decodes runs in the Symbol, Zapf Dingbats and Wingdings fonts with their
//! character sets.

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
        style: None,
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

#[test]
fn math_font_runs_decode_double_struck_letters() {
    // libmwaw-regression `1.0/dev15-4`: "de R dans R" with each R in Mac font 201 ("Math",
    // no font table in a generation 1 file), which libmwaw prints as ℝ.
    let frame = text_frame(&TextFrameSpec::main(1, vec![b"de R dans RNZ\0"]));
    let mut doc = parse(&document(1, &[frame])).unwrap();
    doc.text_frames[0].runs = vec![run(0, 20), run(3, 201), run(4, 20), run(10, 201)];
    assert_eq!(doc.plain_text(Encoding::MacRoman), "de ℝ dans ℝℕℤ");
    // A font table naming 201 otherwise wins; a font named Math decodes the same.
    doc.fonts = vec![font(201, b"Times")];
    assert_eq!(doc.plain_text(Encoding::MacRoman), "de R dans RNZ");
    doc.fonts = vec![font(5, b"Math")];
    doc.text_frames[0].runs = vec![run(0, 20), run(10, 5)];
    assert_eq!(doc.plain_text(Encoding::MacRoman), "de R dans ℝℕℤ");
}

#[test]
fn dingbat_runs_decode_as_pictographs() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"ok n4 J!\0"]));
    let mut doc = parse(&document(6, &[frame])).unwrap();
    doc.fonts = vec![
        font(21, b"Helvetica"),
        font(13, b"Zapf Dingbats"),
        font(0xffff, b"Wingdings"),
    ];
    doc.text_frames[0].runs = vec![run(0, 0), run(3, 1), run(5, 0), run(6, 2), run(7, 0)];
    assert_eq!(
        doc.plain_text(Encoding::MacRoman),
        "ok \u{25a0}\u{2714} \u{263a}!"
    );
}
