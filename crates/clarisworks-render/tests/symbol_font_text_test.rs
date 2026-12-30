//! PDF and HTML text decodes Symbol, Zapf Dingbats and Wingdings runs with the font's own
//! character set, as plain text does (writer parity).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, CharRun, Encoding, FontName};
use clarisworks_render::internals::build::frame_paragraphs;
use support::{document, text_frame, TextFrameSpec};

fn run(start: u32, font_id: u16) -> CharRun {
    CharRun {
        start,
        font_id,
        size: 12,
        ..CharRun::default()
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
fn laid_out_runs_in_symbol_fonts_get_their_characters() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"x a n J\0"]));
    let mut doc = parse(&document(6, &[frame])).unwrap();
    doc.fonts = vec![
        font(21, b"Helvetica"),
        font(23, b"Symbol"),
        font(13, b"Zapf Dingbats"),
        font(0xffff, b"Wingdings"),
    ];
    doc.text_frames[0].runs = vec![run(0, 0), run(2, 1), run(3, 0), run(4, 2), run(5, 0), run(6, 3)];
    let paragraphs = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::MacRoman);
    let text: String = paragraphs[0].runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(text, "x \u{3b1} \u{25a0} \u{263a}");
}
