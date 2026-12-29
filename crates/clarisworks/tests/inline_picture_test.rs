//! Pictures shown by an inline graphic token: the picture objects of the
//! graphics group it names, by the data offset of each.

mod support;

use clarisworks::parse;
use support::graphics::{graphics_zone, group_data, picture_blocks, record, RecordSpec};
use support::pict::pict_v2;
use support::tokens::{token_blocks, TokenSpec};
use support::{document, text_frame, TextFrameSpec};

const RECTANGLE: u8 = 3;
const PICTURE: u8 = 8;

/// A body with a graphic token for zone 2, and zone 2 holding `kind`.
fn file(kind: u8) -> Vec<u8> {
    let mut spec = TextFrameSpec::main(5, vec![b"One\r\x03\rTwo\0"]);
    spec.tokens = token_blocks(5, &[TokenSpec::new(4, 1, 2)]);
    let records = [record(5, &RecordSpec::new(kind, [0.0, 0.0, 12.0, 24.0]))];
    let data = if kind == PICTURE {
        group_data(&[picture_blocks(&pict_v2(24, 12))])
    } else {
        group_data(&[])
    };
    document(5, &[text_frame(&spec), graphics_zone(5, 2, &records), data])
}

#[test]
fn a_picture_group_shows_its_pictures() {
    let doc = parse(&file(PICTURE)).unwrap();
    let pictures = doc.inline_pictures(2);
    assert_eq!(pictures.len(), 1);
    assert_eq!(pictures[0].offset, doc.pictures[0].offset);
}

#[test]
fn only_picture_objects_and_known_zones_count() {
    assert_eq!(parse(&file(RECTANGLE)).unwrap().inline_pictures(2).len(), 0);
    assert_eq!(parse(&file(PICTURE)).unwrap().inline_pictures(7).len(), 0);
}
