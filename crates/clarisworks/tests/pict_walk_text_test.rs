//! The opcode walk under a version 2 PICT's text (ADR 0068): every opcode length class is
//! skipped to the next opcode, and truncated or oversized opcodes give no text instead of
//! reading past the picture.

mod support;

use clarisworks::{pict_text, PictTextRun};
use support::pict::{dh_text, dhdv_text, dv_text, font_name, long_text, op, origin, pict_v2_ops};

fn runs(ops: &[Vec<u8>]) -> Vec<PictTextRun> {
    pict_text(&pict_v2_ops(&ops.concat()))
        .expect("the picture draws text")
        .runs
}

/// One opcode of every data-length class the walk knows, none of them text.
fn every_length_class() -> Vec<Vec<u8>> {
    let region = [0, 10, 0, 0, 0, 0, 0, 10, 0, 10];
    let poly = [0, 14, 0, 0, 0, 0, 0, 10, 0, 10, 0, 5, 0, 5];
    vec![
        op(0x0000, &[]),                                      // NOP
        op(0x0038, &[]),                                      // frameSameRect
        op(0x8000, &[]),                                      // reserved, no data
        op(0x0011, &[2]),                                     // one byte
        op(0x00a0, &[0, 130]),                                // ShortComment
        op(0x0068, &[0, 0, 0, 90]),                           // frameSameArc
        op(0x001b, &[1, 2, 3, 4, 5, 6]),                      // RGBBkCol
        op(0x0010, &[0, 1, 0, 1, 0, 1, 0, 1]),                // TxRatio
        op(0x0060, &[0, 0, 0, 0, 0, 10, 0, 10, 0, 0, 0, 90]), // frameArc
        op(0x0c00, &[0; 24]),                                 // HeaderOp again
        op(0x0001, &region),                                  // Clip: the size counts itself
        op(0x0070, &poly),                                    // framePoly
        op(0x002d, &[0, 3, 9, 9, 9]),                         // LineJustify: length word
        op(0x00a1, &[0, 100, 0, 3, 7, 7, 7]),                 // LongComment
        op(0x00d0, &[0, 0, 0, 5, 1, 2, 3, 4, 5]),             // reserved: 32-bit length
        op(0x8100, &[0, 0, 0, 2, 1, 2]),                      // reserved: 32-bit length
        op(0x0200, &[0x00, 0x28, 0, 0]),                      // reserved: high byte × 2 (looks like text)
    ]
}

#[test]
fn every_length_class_is_skipped_to_the_next_opcode() {
    let mut ops = every_length_class();
    ops.push(long_text(3, 4, b"after"));
    let found = runs(&ops);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].text.as_slice(), found[0].h, found[0].v),
        (&b"after"[..], 3.0, 4.0)
    );
}

#[test]
fn a_cut_picture_gives_no_text_at_any_length() {
    let mut ops = every_length_class();
    ops.extend([
        long_text(10, 20, b"A"),
        dh_text(30, b"B"),
        dv_text(15, b"C"),
        dhdv_text(5, 0, b"D"),
        origin(1, 1),
    ]);
    ops.push(font_name(5, b"Chicago"));
    let pict = pict_v2_ops(&ops.concat());
    assert!(pict_text(&pict).is_some());
    for len in 0..pict.len() - 1 {
        assert!(pict_text(&pict[..len]).is_none(), "cut at {len}");
    }
}

#[test]
fn an_opcode_claiming_more_data_than_the_picture_has_gives_no_text() {
    let after = long_text(0, 0, b"x");
    for oversized in [
        op(0x0028, &[0, 0, 0, 0, 200, b'a']),  // LongText of 200 characters
        op(0x00d0, &[0xff, 0xff, 0xff, 0xff]), // 4 GiB of reserved data
        op(0x0001, &[0xff, 0xf0, 0, 0]),       // a huge clip region
        op(0x00a1, &[0, 100, 0xff, 0xff]),     // LongComment
        op(0x002c, &[0xff, 0xff, 0, 1]),       // FontName
        op(0x7f00, &[]),                       // reserved: 254 bytes
    ] {
        let pict = pict_v2_ops(&[after.clone(), oversized.clone()].concat());
        assert!(pict_text(&pict).is_none(), "{oversized:02x?}");
    }
}

#[test]
fn a_pixel_map_or_a_version_1_picture_gives_no_text() {
    assert!(pict_text(&pict_v2_ops(
        &[long_text(0, 0, b"x"), op(0x0098, &[0, 0])].concat()
    ))
    .is_none());
    let mut v1 = pict_v2_ops(&long_text(0, 0, b"x"));
    v1[10..12].copy_from_slice(&[0x11, 0x01]);
    assert!(pict_text(&v1).is_none());
    assert!(pict_text(&[0; 12]).is_none());
}
