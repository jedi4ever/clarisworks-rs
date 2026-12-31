//! Tests of `record.rs`: the type byte of each generation and the kinds it gives.

use super::{parse_record, RecordType};
use crate::byte_reader::ByteReader;
use crate::graphics::object::{ObjectKind, ZoneKind};
use crate::Generation;

fn kind(type_byte: u8, generation: Generation) -> ObjectKind {
    let mut bytes = vec![0u8; 50];
    bytes[0] = type_byte;
    parse_record(&ByteReader::new(&bytes), 0, bytes.len(), generation)
        .unwrap()
        .object
        .kind
}

#[test]
fn claris_works_1_numbers_its_types_its_own_way() {
    let v1 = |byte| RecordType::from_byte(byte, Generation::ClarisWorks1);
    assert_eq!(v1(4), RecordType::Line);
    assert_eq!(v1(8), RecordType::Arc);
    assert_eq!(v1(11), RecordType::Picture);
    assert_eq!(v1(12), RecordType::Chart);
    assert_eq!(v1(2), RecordType::Unknown(2));
    let v1 = Generation::ClarisWorks1;
    assert!(matches!(kind(8, v1), ObjectKind::Arc { .. }));
    assert_eq!(kind(11, v1), ObjectKind::Picture { data_offset: None });
    assert_eq!(kind(12, v1), ObjectKind::Chart(None));
    assert_eq!(kind(13, v1), ObjectKind::DatabaseField);
    assert_eq!(kind(2, v1), ObjectKind::Unknown(2));
}

#[test]
fn later_generations_add_movies_and_quick_time() {
    let v5 = Generation::ClarisWorks5;
    assert_eq!(kind(14, v5), ObjectKind::Movie);
    assert_eq!(kind(18, v5), ObjectKind::QuickTime { data_offset: None });
    assert_eq!(kind(12, v5), ObjectKind::Unknown(12));
    assert_eq!(RecordType::from_byte(8, v5), RecordType::Picture);
}

#[test]
fn a_record_shorter_than_its_common_part_is_refused() {
    let bytes = [0u8; 40];
    let reader = ByteReader::new(&bytes);
    assert!(parse_record(&reader, 0, 31, Generation::ClarisWorks5).is_none());
    assert!(parse_record(&reader, 0, 29, Generation::ClarisWorks1).is_none());
    assert!(parse_record(&reader, 0, 30, Generation::ClarisWorks1).is_some());
}

#[test]
fn zone_kind_bytes() {
    let kinds: Vec<ZoneKind> = (0u8..=7).map(ZoneKind::from_byte).collect();
    assert_eq!(
        kinds,
        [
            ZoneKind::Graphics,
            ZoneKind::Text,
            ZoneKind::Spreadsheet,
            ZoneKind::Database,
            ZoneKind::Painting,
            ZoneKind::Presentation,
            ZoneKind::Table,
            ZoneKind::Unknown(7),
        ]
    );
}

#[test]
fn the_wrap_gutter_is_byte_39_from_claris_works_5_on() {
    // AppleScript set `wrap gutter` 5 and 12 on rectangles in AppleWorks 6 (`guest/
    // wrap-documents.applescript`): only byte 39 changed; ClarisWorks 5 files store 5 there
    // for 292 of 295 regular-wrap objects (public corpus), byte 38 being a flag.
    let mut bytes = vec![0u8; 50];
    bytes[0] = 3;
    (bytes[38], bytes[39]) = (1, 12);
    let gutter = |generation| {
        parse_record(&ByteReader::new(&bytes), 0, bytes.len(), generation)
            .unwrap()
            .object
            .style
            .wrap_gutter
    };
    assert_eq!(gutter(Generation::AppleWorks6), Some(12));
    assert_eq!(gutter(Generation::ClarisWorks5), Some(12));
    assert_eq!(
        gutter(Generation::ClarisWorks4),
        None,
        "not known before ClarisWorks 5"
    );
}
