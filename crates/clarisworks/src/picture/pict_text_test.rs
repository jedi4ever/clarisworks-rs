use super::pict_text;
use crate::picture::pict_walk::tests::picture;
use crate::picture::pict_walk::walk_v2;

/// The opcodes of public `Family and Friends List`'s notes picture, shortened.
fn notes() -> Vec<u8> {
    let mut ops = vec![0x00, 0x0c, 0xff, 0xe7, 0xff, 0xe6]; // Origin -25, -26
    ops.extend_from_slice(&[0x00, 0x1a, 0, 0, 0x66, 0x66, 0x33, 0x33]); // green
    ops.extend_from_slice(&[0x00, 0x2c, 0, 12, 0, 21, 9]); // FontName 21 Helvetica
    ops.extend_from_slice(b"Helvetica");
    ops.extend_from_slice(&[0x00, 0x03, 0, 21, 0x00, 0x04, 1, 0, 0x00, 0x0d, 0, 9]);
    ops.extend_from_slice(&[0x00, 0x2a, 9, 6]); // DVText 9
    ops.extend_from_slice(b"Notes ");
    ops.extend_from_slice(&[0x00, 0x04, 3, 0, 0x00, 0x29, 94, 6]); // DHText 94
    ops.extend_from_slice(b"Family");
    ops.extend_from_slice(&[0x00, 0x04, 0, 0, 0x00, 0x28, 0, 31, 0, 0, 4]); // LongText 31, 0
    ops.extend_from_slice(b"This\0");
    picture(&ops)
}

#[test]
fn reads_each_string_with_its_place_font_face_and_colour() {
    let text = pict_text(&notes()).expect("text");
    let places: Vec<(f32, f32, bool)> = text.runs.iter().map(|r| (r.h, r.v, r.continues)).collect();
    // Origin -25, -26: what follows is drawn 25 right and 26 down in the picture.
    assert_eq!(
        places,
        vec![(25.0, 35.0, false), (119.0, 35.0, true), (25.0, 57.0, false)]
    );
    let first = &text.runs[0];
    assert_eq!(first.text, b"Notes ");
    assert_eq!(
        (first.font_name.as_deref(), first.font_id),
        (Some("Helvetica"), 21)
    );
    assert_eq!((first.size, first.face, first.color), (9, 1, [0, 0x6666, 0x3333]));
    assert_eq!((text.runs[1].face, text.runs[2].face), (3, 0));
}

#[test]
fn the_picture_without_text_keeps_every_other_opcode() {
    let pict = notes();
    let text = pict_text(&pict).unwrap();
    assert_eq!(text.without_text.len(), pict.len());
    let before = walk_v2(&pict).unwrap();
    let after = walk_v2(&text.without_text).unwrap();
    assert_eq!(before.len(), after.len());
    assert!(after.iter().all(|op| !(0x0028..=0x002b).contains(&op.opcode)));
    // The three strings and the `FontName`.
    assert_eq!(after.iter().filter(|op| op.opcode == 0x0024).count(), 4);
    assert!(pict_text(&text.without_text).is_none());
}

#[test]
fn no_text_or_no_walk_gives_nothing() {
    assert!(pict_text(&picture(&[0x00, 0x1e])).is_none());
    assert!(pict_text(&picture(&[0x00, 0x2a, 9, 1, b'x', 0, 0x00, 0x98])).is_none());
}
