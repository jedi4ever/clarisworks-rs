mod support;

use clarisworks::{parse, Encoding, FramePosition};
use support::{document, text_frame, Run, TextFrameSpec};

#[test]
fn reads_the_main_text_frame() {
    let frame = text_frame(&TextFrameSpec::main(5, vec![b"Hello\rWorld\0"]));
    let doc = parse(&document(5, &[frame])).expect("parse");
    assert_eq!(doc.text_frames.len(), 1);
    let main = doc.main_text_frame().expect("main frame");
    assert_eq!(main.zone_id, 1);
    assert_eq!(main.position, FramePosition::Main);
    assert_eq!(main.text, b"Hello\rWorld");
}

#[test]
fn joins_chunks_before_decoding() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"Hel", b"lo\0"]));
    let doc = parse(&document(6, &[frame])).unwrap();
    assert_eq!(doc.main_text_frame().unwrap().text, b"Hello");
}

#[test]
fn plain_text_turns_returns_into_newlines_and_drops_the_last_one() {
    let frame = text_frame(&TextFrameSpec::main(4, vec![b"a\tb\rc\r\0"]));
    let doc = parse(&document(4, &[frame])).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "a\tb\nc");
}

#[test]
fn decodes_mac_roman_by_default() {
    let frame = text_frame(&TextFrameSpec::main(5, vec![b"caf\x8e\0"]));
    let doc = parse(&document(5, &[frame])).unwrap();
    assert_eq!(doc.plain_text(Encoding::MacRoman), "café");
    assert_eq!(doc.plain_text(Encoding::Windows1252), "caf\u{17d}");
}

#[test]
fn reads_character_runs_for_each_generation() {
    for generation in [1u8, 2, 4, 5, 6] {
        let mut spec = TextFrameSpec::main(generation, vec![b"Bold plain\0"]);
        spec.runs = vec![
            Run {
                start: 0,
                font: 3,
                face: 1,
                size: 12,
            },
            Run {
                start: 4,
                font: 3,
                face: 0,
                size: 12,
            },
        ];
        let doc = parse(&document(generation, &[text_frame(&spec)])).unwrap();
        let runs = &doc.main_text_frame().expect("frame").runs;
        assert_eq!(runs.len(), 2, "generation {generation}");
        assert!(runs[0].face.bold() && !runs[1].face.bold());
        assert_eq!((runs[1].start, runs[1].font_id, runs[1].size), (4, 3, 12));
    }
}

#[test]
fn keeps_the_text_when_the_character_runs_do_not_validate() {
    let mut spec = TextFrameSpec::main(5, vec![b"Hello\0"]);
    let run = |start| Run {
        start,
        font: 1,
        face: 0,
        size: 12,
    };
    spec.runs = vec![run(4), run(0)]; // out of order
    let doc = parse(&document(5, &[text_frame(&spec)])).expect("parse");
    let main = doc.main_text_frame().expect("frame kept");
    assert_eq!(main.text, b"Hello");
    assert_eq!(main.runs, vec![]);
}

#[test]
fn classifies_header_footer_and_footnote_frames() {
    let mut frames = vec![text_frame(&TextFrameSpec::main(5, vec![b"body\0"]))];
    for (zone_id, text_type) in [(2u16, 0x20u8), (3, 0x40), (4, 0x60), (5, 0x80)] {
        let mut spec = TextFrameSpec::main(5, vec![b"x\0"]);
        spec.zone_id = zone_id;
        spec.text_type = text_type;
        frames.push(text_frame(&spec));
    }
    let doc = parse(&document(5, &frames)).unwrap();
    let positions: Vec<_> = doc.text_frames.iter().map(|f| f.position).collect();
    let expected = [
        FramePosition::Main,
        FramePosition::Header,
        FramePosition::Footer,
        FramePosition::Footnote,
        FramePosition::Frame,
    ];
    assert_eq!(positions, expected);
}

#[test]
fn ignores_dset_tags_that_do_not_validate() {
    let mut frame = text_frame(&TextFrameSpec::main(5, vec![b"Hello\0"]));
    let last = frame.len() - 1;
    frame.truncate(last); // the chunk no longer fits the file
    let doc = parse(&document(5, &[frame])).unwrap();
    assert_eq!(doc.text_frames, vec![]);
}

#[test]
fn never_panics_on_truncated_input() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"Some text\rmore\0"]));
    let bytes = document(6, &[frame]);
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
