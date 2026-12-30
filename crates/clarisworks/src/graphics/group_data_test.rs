//! Tests of `group_data.rs`: which blocks each object takes, the optional zero word, and
//! data that does not validate.

use super::read_group_data;
use crate::byte_reader::ByteReader;
use crate::graphics::object::ObjectKind;
use crate::graphics::record::{parse_record, Record};
use crate::Generation;

const POLYGON: u8 = 7;
const PICTURE: u8 = 8;
const OLD_TEXT_BOX: u8 = 11;
const QUICKTIME: u8 = 18;

fn record(type_byte: u8) -> Record {
    let mut bytes = vec![0u8; 46];
    bytes[0] = type_byte;
    parse_record(&ByteReader::new(&bytes), 0, bytes.len(), Generation::ClarisWorks5).unwrap()
}

fn block(body: &[u8]) -> Vec<u8> {
    let mut out = u32::try_from(body.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(body);
    out
}

/// An empty group header, then `rest`.
fn data(rest: &[&[u8]]) -> Vec<u8> {
    let mut out = block(&[]);
    for part in rest {
        out.extend_from_slice(part);
    }
    out
}

fn kinds(bytes: &[u8], types: &[u8]) -> Vec<ObjectKind> {
    let mut records: Vec<Record> = types.iter().map(|&t| record(t)).collect();
    read_group_data(&ByteReader::new(bytes), 0, &mut records, Generation::ClarisWorks5);
    records.into_iter().map(|r| r.object.kind).collect()
}

/// A polygon block of one 8-byte point at y 1, x 2.
fn one_point() -> Vec<u8> {
    let mut body = vec![0, 1, 0xff, 0xff, 0, 0, 0, 8, 0, 0, 0, 1];
    body.extend_from_slice(&[0, 0, 1, 0, 0, 0, 2, 0]);
    block(&body)
}

#[test]
fn one_zero_word_may_come_before_the_first_object_block() {
    let bytes = data(&[&[0, 0, 0, 0], &one_point()]);
    let [ObjectKind::Polygon { points, .. }] = &kinds(&bytes, &[POLYGON])[..] else {
        panic!("one polygon expected");
    };
    assert_eq!((points[0].at.x, points[0].at.y), (2.0, 1.0));
}

#[test]
fn blocks_that_do_not_hold_their_data_leave_the_object_as_it_was() {
    // A polygon struct whose points run past the block, a picture block too short for a
    // PICT, an old text box block too short to name its zone.
    let bad_polygon = block(&[0, 9, 0xff, 0xff, 0, 0, 0, 8, 0, 0, 0, 1]);
    let short_pict = block(&[0; 8]);
    let short_box = block(&[0; 4]);
    let bytes = data(&[&bad_polygon, &short_pict, &block(&[]), &short_box]);
    let found = kinds(&bytes, &[POLYGON, PICTURE, OLD_TEXT_BOX]);
    assert!(matches!(&found[0], ObjectKind::Polygon { points, .. } if points.is_empty()));
    assert_eq!(found[1], ObjectKind::Picture { data_offset: None });
    assert!(
        matches!(found[2], ObjectKind::Zone { zone_id: 0, .. }),
        "{:?}",
        found[2]
    );
}

#[test]
fn a_quick_time_object_reads_its_qtim_record_after_one_zero_word() {
    let mut qtim = b"QTIM\0\0\0\0raw \0\0\0\x04".to_vec();
    qtim.extend_from_slice(&[1, 2, 3, 4]);
    let bytes = data(&[&[0, 0, 0, 0], &qtim]);
    assert_eq!(
        kinds(&bytes, &[QUICKTIME]),
        [ObjectKind::QuickTime { data_offset: Some(8) }]
    );
    // Without a QTIM record the objects after it get nothing.
    let bytes = data(&[b"JUNKJUNKJUNKJUNK", &one_point()]);
    let found = kinds(&bytes, &[QUICKTIME, POLYGON]);
    assert_eq!(found[0], ObjectKind::QuickTime { data_offset: None });
    assert!(matches!(&found[1], ObjectKind::Polygon { points, .. } if points.is_empty()));
}
