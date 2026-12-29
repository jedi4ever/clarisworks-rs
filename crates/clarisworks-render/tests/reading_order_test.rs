//! The reading-order layer: a document as a flat sequence of blocks before layout.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::internals::build::{reading_order, FlowBlock};
use support::pict::{embedded, pict_v2};
use support::{document, text_frame, TextFrameSpec};

fn frame(zone_id: u16, text_type: u8, text: &[u8]) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    text_frame(&TextFrameSpec {
        zone_id,
        text_type,
        ..TextFrameSpec::main(6, vec![&chunk])
    })
}

fn block_text(block: &FlowBlock) -> String {
    match block {
        FlowBlock::Paragraph(p) => p.runs.iter().map(|r| r.text.as_str()).collect(),
        FlowBlock::Notes(notes) => format!("notes:{}", notes.len()),
        FlowBlock::Media(media) => format!("media:{}x{}", media.width, media.height),
    }
}

#[test]
fn body_then_pictures_then_footnotes() {
    let mut file = document(6, &[frame(1, 0, b"First\rSecond"), frame(9, 0x60, b"A note")]);
    file.extend_from_slice(&embedded(&pict_v2(24, 12)));
    let doc = parse(&file).unwrap();
    let flow = reading_order(&doc, Encoding::MacRoman);
    let texts: Vec<String> = flow.blocks.iter().map(block_text).collect();
    assert_eq!(texts, ["First", "Second", "media:24x12", "notes:1"]);
}

#[test]
fn undecodable_pictures_stay_as_placeholders_with_a_warning() {
    let mut file = document(6, &[]);
    file.extend_from_slice(&embedded(&pict_v2(24, 12)));
    let mut doc = parse(&file).unwrap();
    doc.pictures[0].data = vec![0xee; 40];
    let flow = reading_order(&doc, Encoding::MacRoman);
    let FlowBlock::Media(media) = &flow.blocks[0] else {
        panic!("media block")
    };
    assert!(media.image.is_none());
    assert_eq!(flow.warnings.len(), 1);
    assert!(flow.warnings[0].contains("picture 1"), "{:?}", flow.warnings);
}

#[test]
fn column_and_section_breaks_end_the_paragraph() {
    let doc = parse(&document(6, &[frame(1, 0, b"one\x01two\x0cthree")])).unwrap();
    let flow = reading_order(&doc, Encoding::MacRoman);
    let texts: Vec<String> = flow.blocks.iter().map(block_text).collect();
    assert_eq!(texts, ["one", "two", "three"]);
    let breaks: Vec<bool> = flow
        .blocks
        .iter()
        .map(|b| matches!(b, FlowBlock::Paragraph(p) if p.column_break_before))
        .collect();
    assert_eq!(
        breaks,
        [false, true, true],
        "linked frames start a new frame there"
    );
}

#[test]
fn empty_document_has_no_blocks() {
    let doc = parse(&document(6, &[])).unwrap();
    let flow = reading_order(&doc, Encoding::MacRoman);
    assert!(flow.blocks.is_empty() && flow.warnings.is_empty());
}

#[test]
fn inline_pictures_stay_in_their_token_paragraph() {
    use support::graphics::{graphics_zone, group_data, picture_blocks, record, RecordSpec};
    use support::tokens::{token_blocks, TokenSpec};
    let mut spec = support::TextFrameSpec::main(5, vec![b"One\r\x03\rTwo\0"]);
    spec.tokens = token_blocks(5, &[TokenSpec::new(4, 1, 2)]);
    let records = [record(5, &RecordSpec::new(8, [0.0, 0.0, 12.0, 24.0]))];
    let zones = [
        text_frame(&spec),
        graphics_zone(5, 2, &records),
        group_data(&[picture_blocks(&pict_v2(24, 12))]),
    ];
    let doc = parse(&document(5, &zones)).unwrap();
    let flow = reading_order(&doc, Encoding::MacRoman);
    let texts: Vec<String> = flow.blocks.iter().map(block_text).collect();
    assert_eq!(
        texts,
        ["One", "\u{fffc}", "Two"],
        "an object run, not a media block after the body"
    );
}
