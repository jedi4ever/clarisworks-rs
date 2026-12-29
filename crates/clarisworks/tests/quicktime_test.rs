mod support;

use clarisworks::{parse, parse_with, Limits, ObjectKind, PictureFormat, PictureKind};
use support::graphics::{graphics_zone, group_data, record, RecordSpec};
use support::pict::embedded;
use support::quicktime::{qtim_record, quicktime_pict, tiny_jpeg};

fn document_with(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = support::header(6, 0, 600);
    for part in parts {
        bytes.extend_from_slice(part);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
    }
    bytes
}

#[test]
fn finds_qtim_records_with_their_jpeg_payload_and_size() {
    let jpeg = tiny_jpeg(6, 4, 400);
    let record = qtim_record(b"JPG ", &jpeg);
    let doc = parse(&document_with(&[record])).unwrap();
    assert_eq!(doc.pictures.len(), 1);
    let picture = &doc.pictures[0];
    assert_eq!(picture.kind, PictureKind::Embedded);
    assert_eq!(picture.format, PictureFormat::QuickTimeRecord);
    let image = picture.quicktime.as_ref().expect("QuickTime image");
    assert_eq!(image.codec, "JPG ");
    assert_eq!((image.width, image.height), (6, 4));
    assert_eq!((picture.width(), picture.height()), (6, 4));
    assert_eq!(picture.quicktime_payload(), Some(&jpeg[..]));
    assert!(image.is_jpeg());
}

#[test]
fn finds_the_quicktime_image_inside_a_pict() {
    for mask in [false, true] {
        let jpeg = tiny_jpeg(8, 8, 300);
        let pict = quicktime_pict(8, 8, b"jpeg", &jpeg, mask);
        let doc = parse(&document_with(&[embedded(&pict)])).unwrap();
        let picture = &doc.pictures[0];
        assert_eq!(picture.format, PictureFormat::Pict);
        assert_eq!(picture.data, pict);
        let image = picture.quicktime.as_ref().expect("QuickTime image");
        assert_eq!(
            (image.codec.as_str(), image.width, image.height, image.depth),
            ("jpeg", 8, 8, Some(24))
        );
        assert_eq!(picture.quicktime_payload(), Some(&jpeg[..]), "mask {mask}");
    }
}

#[test]
fn plain_picts_have_no_quicktime_image() {
    let doc = parse(&document_with(&[embedded(&support::pict::pict_v2(4, 4))])).unwrap();
    assert_eq!(doc.pictures[0].quicktime, None);
}

#[test]
fn refuses_qtim_records_that_do_not_validate() {
    let mut short = qtim_record(b"JPG ", &tiny_jpeg(8, 8, 300));
    short.truncate(short.len() - 1);
    let mut odd_codec = qtim_record(b"JPG ", &[1, 2, 3]);
    odd_codec[8] = 0x01;
    let empty = qtim_record(b"JPG ", &[]);
    for bytes in [short, odd_codec, empty] {
        assert_eq!(
            parse(
                &support::header(6, 0, 600)
                    .into_iter()
                    .chain(bytes)
                    .collect::<Vec<_>>()
            )
            .unwrap()
            .pictures,
            vec![]
        );
    }
}

#[test]
fn quicktime_objects_point_at_their_qtim_record() {
    let records = vec![record(6, &RecordSpec::new(18, [0.0, 0.0, 4.0, 6.0]))];
    let qtim = qtim_record(b"JPG ", &tiny_jpeg(6, 4, 400));
    let data = group_data(&[vec![0, 0, 0, 0], qtim]);
    let mut bytes = support::header(6, 0, 512);
    bytes.extend_from_slice(&graphics_zone(6, 1, &records));
    bytes.extend_from_slice(&data);
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    let doc = parse(&bytes).unwrap();
    let ObjectKind::QuickTime {
        data_offset: Some(offset),
    } = doc.graphics[0].objects[0].kind
    else {
        panic!(
            "QuickTime object with data expected: {:?}",
            doc.graphics[0].objects[0].kind
        );
    };
    assert!(doc
        .pictures
        .iter()
        .any(|p| p.offset == offset && p.format == PictureFormat::QuickTimeRecord));
    assert_eq!(doc.inline_pictures(1).len(), 1);
}

#[test]
fn limits_cap_the_pixels_a_quicktime_image_declares() {
    let pict = quicktime_pict(200, 100, b"raw ", &[0; 16], false);
    let bytes = document_with(&[embedded(&pict)]);
    let mut limits = Limits::default();
    limits.max_quicktime_pixels = 19_999;
    assert!(parse_with(&bytes, &limits).is_err());
    limits.max_quicktime_pixels = 20_000;
    assert_eq!(parse_with(&bytes, &limits).unwrap().pictures.len(), 1);
}

#[test]
fn truncating_quicktime_pictures_never_panics() {
    let parts = [
        qtim_record(b"JPG ", &tiny_jpeg(6, 4, 400)),
        embedded(&quicktime_pict(8, 8, b"tiff", &[7; 40], true)),
    ];
    let full = document_with(&parts);
    for len in 0..full.len() {
        let _ = parse(&full[..len]);
    }
}
