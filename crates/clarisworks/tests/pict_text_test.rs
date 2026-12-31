//! The text a version 2 PICT draws (ADR 0068): every text opcode, `Origin` and fonts. The
//! opcode walk under it: `pict_walk_text_test.rs`.

mod support;

use clarisworks::{pict_text, PictTextRun};
use support::pict::{dh_text, dhdv_text, dv_text, font_name, long_text, op, origin, pict_v2_ops};

fn runs(ops: &[Vec<u8>]) -> Vec<PictTextRun> {
    pict_text(&pict_v2_ops(&ops.concat()))
        .expect("the picture draws text")
        .runs
}

fn places(runs: &[PictTextRun]) -> Vec<(&[u8], f32, f32, bool)> {
    runs.iter()
        .map(|r| (r.text.as_slice(), r.h, r.v, r.continues))
        .collect()
}

/// Each text opcode once: `LongText` sets the place, the others move from the last text.
fn every_text_opcode() -> Vec<Vec<u8>> {
    vec![
        long_text(10, 20, b"A"),
        dh_text(30, b"B"),
        dv_text(15, b"C"),
        dhdv_text(5, 0, b"D"),
        dhdv_text(5, 10, b"E"),
    ]
}

#[test]
fn each_text_opcode_draws_its_string_where_it_moves_to() {
    let found = runs(&every_text_opcode());
    assert_eq!(
        places(&found),
        vec![
            (&b"A"[..], 10.0, 20.0, false),
            (b"B", 40.0, 20.0, true),
            (b"C", 40.0, 35.0, false),
            (b"D", 45.0, 35.0, true),
            (b"E", 50.0, 45.0, false),
        ]
    );
    // The first text of a picture continues nothing, even when it moves right.
    assert_eq!(
        places(&runs(&[dh_text(12, b"x")])),
        vec![(&b"x"[..], 12.0, 0.0, false)]
    );
}

#[test]
fn origin_shifts_what_follows_and_adds_up() {
    let found = runs(&[
        long_text(0, 0, b"a"),
        origin(-10, -5),
        long_text(0, 0, b"b"),
        origin(-10, -5),
        long_text(0, 0, b"c"),
        origin(30, 10),
        long_text(0, 0, b"d"),
    ]);
    let at: Vec<(f32, f32)> = found.iter().map(|r| (r.h, r.v)).collect();
    assert_eq!(at, vec![(0.0, 0.0), (10.0, 5.0), (20.0, 10.0), (-10.0, 0.0)]);
}

#[test]
fn a_string_whose_place_leaves_the_coordinate_range_is_left_to_the_pixels() {
    let pict = pict_v2_ops(
        &[
            origin(-32000, 0),
            origin(-32000, 0),
            long_text(1000, 0, b"far"),
            origin(32000, 0),
            origin(32000, 0),
            long_text(7, 8, b"near"),
        ]
        .concat(),
    );
    let text = pict_text(&pict).expect("text");
    assert_eq!(places(&text.runs), vec![(&b"near"[..], 7.0, 8.0, false)]);
    // The far string keeps its opcode, so the raster decoder still draws it.
    let far = text
        .without_text
        .windows(6)
        .filter(|w| w == &[0x00, 0x28, 0, 0, 0x03, 0xe8])
        .count();
    assert_eq!(far, 1);
}

#[test]
fn fonts_sizes_faces_and_colours_follow_the_state_opcodes() {
    let found = runs(&[
        long_text(0, 0, b"default"),
        font_name(3, b"Geneva"),
        op(0x0003, &[0, 3]),                      // TxFont 3
        op(0x000d, &[0, 14]),                     // TxSize 14
        op(0x0004, &[2]),                         // TxFace italic
        op(0x001a, &[0xff, 0xff, 0, 0, 0x80, 0]), // RGBFgCol
        long_text(0, 10, b"geneva"),
        font_name(3, b"Monaco"), // the same number named again
        long_text(0, 20, b"monaco"),
        op(0x0003, &[0, 4]), // a font the picture never names
        long_text(0, 30, b"four"),
    ]);
    let fonts: Vec<(Option<&str>, i16)> = found
        .iter()
        .map(|r| (r.font_name.as_deref(), r.font_id))
        .collect();
    assert_eq!(
        fonts,
        vec![(None, 0), (Some("Geneva"), 3), (Some("Monaco"), 3), (None, 4)]
    );
    assert_eq!((found[0].size, found[0].face, found[0].color), (0, 0, [0, 0, 0]));
    assert_eq!(
        (found[1].size, found[1].face, found[1].color),
        (14, 2, [0xffff, 0, 0x8000])
    );
}

#[test]
fn a_font_name_longer_than_its_opcode_names_no_font() {
    // FontName's length word says 3 bytes (font 5, a name of 20 characters): the name would
    // run into the opcodes after it.
    let found = runs(&[
        op(0x002c, &[0, 3, 0, 5, 20]),
        op(0x0003, &[0, 5]),
        long_text(0, 0, b"Helvetica text"),
    ]);
    assert_eq!((found[0].font_name.as_deref(), found[0].font_id), (None, 5));
    // A length word too short for the font number names nothing either.
    let found = runs(&[op(0x002c, &[0, 1, 0]), op(0x0003, &[0, 0]), long_text(0, 0, b"y")]);
    assert_eq!(found[0].font_name, None);
}
