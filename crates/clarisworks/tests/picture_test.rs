mod support;

use clarisworks::{parse, PictureKind};
use support::pict::{embedded, pict_v1, pict_v2, preview};

fn document_with(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = support::header(5, 0, 600);
    for part in parts {
        bytes.extend_from_slice(part);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
    }
    bytes
}

#[test]
fn finds_embedded_version_2_pictures() {
    let pict = pict_v2(40, 30);
    let doc = parse(&document_with(&[embedded(&pict)])).unwrap();
    assert_eq!(doc.pictures.len(), 1);
    let picture = &doc.pictures[0];
    assert_eq!(picture.kind, PictureKind::Embedded);
    assert_eq!(picture.version, 2);
    assert_eq!((picture.width(), picture.height()), (40, 30));
    assert_eq!(picture.data, pict);
}

#[test]
fn finds_version_1_pictures() {
    let doc = parse(&document_with(&[embedded(&pict_v1(8, 9))])).unwrap();
    assert_eq!(doc.pictures[0].version, 1);
}

#[test]
fn marks_the_saved_preview() {
    let doc = parse(&document_with(&[
        embedded(&pict_v2(5, 5)),
        preview(&pict_v2(128, 128)),
    ]))
    .unwrap();
    let kinds: Vec<_> = doc.pictures.iter().map(|p| p.kind).collect();
    assert_eq!(kinds, vec![PictureKind::Embedded, PictureKind::Preview]);
}

#[test]
fn rejects_version_1_pictures_without_an_end_opcode() {
    let mut pict = pict_v1(10, 10);
    let last = pict.len() - 1;
    pict[last] = 0x00;
    assert_eq!(
        parse(&document_with(&[embedded(&pict)])).unwrap().pictures,
        vec![]
    );
}

#[test]
fn rejects_version_1_pictures_whose_size_word_disagrees() {
    let mut stored = embedded(&pict_v1(10, 10));
    stored[5] ^= 0x01; // corrupt the picture's own size word
    assert_eq!(parse(&document_with(&[stored])).unwrap().pictures, vec![]);
}

#[test]
fn accepts_version_2_pictures_with_a_stale_size_word_and_padding() {
    // corpus: version 2 size words are often stale (a 16-bit field cannot hold
    // large pictures) and some pictures carry zero padding after the end opcode.
    let mut pict = pict_v2(10, 10);
    pict[1] ^= 0x40;
    pict.extend_from_slice(&[0; 12]);
    let doc = parse(&document_with(&[embedded(&pict)])).unwrap();
    assert_eq!(doc.pictures.len(), 1);
    assert_eq!(doc.pictures[0].data, pict);
}

#[test]
fn requires_the_full_version_2_header() {
    let mut pict = pict_v2(10, 10);
    pict[14] = 0x0b; // 0c00 header opcode replaced
    assert_eq!(
        parse(&document_with(&[embedded(&pict)])).unwrap().pictures,
        vec![]
    );
}

#[test]
fn rejects_an_empty_frame() {
    let doc = parse(&document_with(&[embedded(&pict_v2(0, 10))])).unwrap();
    assert_eq!(doc.pictures, vec![]);
}

#[test]
fn never_panics_on_truncated_input() {
    let bytes = document_with(&[embedded(&pict_v2(20, 20)), preview(&pict_v1(4, 4))]);
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
