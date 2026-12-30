//! Text-style hooks: font family from the font table, run colours.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, CharRun, Document, Face, FontName};
use clarisworks_render::internals::build::hooks::{font_family, run_color};
use clarisworks_render::style::{FontFamily, Rgb};
use support::{document, text_frame, TextFrameSpec};

fn doc(generation: u8) -> Document {
    let chunk = b"Hello\0".to_vec();
    parse(&document(
        generation,
        &[text_frame(&TextFrameSpec::main(generation, vec![&chunk]))],
    ))
    .unwrap()
}

fn run(font_id: u16) -> CharRun {
    CharRun {
        start: 0,
        font_id,
        face: Face(0),
        size: 12,
        color: None,
        line_face: 0,
        style: None,
    }
}

fn font(id: u16, name: &[u8]) -> FontName {
    FontName {
        id,
        script: 2,
        name: name.to_vec(),
    }
}

#[test]
fn v4_to_6_runs_index_the_font_table() {
    let mut doc = doc(6);
    doc.fonts = vec![
        font(21, b"Helvetica"),
        font(22, b"Courier New"),
        font(20, b"Times"),
    ];
    assert_eq!(font_family(&doc, &run(0)), FontFamily::Sans);
    assert_eq!(font_family(&doc, &run(1)), FontFamily::Mono);
    assert_eq!(font_family(&doc, &run(2)), FontFamily::Serif);
    assert_eq!(font_family(&doc, &run(9)), FontFamily::Serif, "outside the table");
}

#[test]
fn v1_to_3_keep_classic_mac_font_numbers_and_prefer_a_stored_name() {
    let mut doc = doc(2);
    assert_eq!(font_family(&doc, &run(21)), FontFamily::Sans);
    assert_eq!(font_family(&doc, &run(4)), FontFamily::Mono);
    assert_eq!(font_family(&doc, &run(20)), FontFamily::Serif);
    doc.fonts = vec![font(300, b"Monaco")];
    assert_eq!(font_family(&doc, &run(300)), FontFamily::Mono);
}

#[test]
fn run_colour_comes_from_the_run() {
    let doc = doc(6);
    assert_eq!(run_color(&doc, &run(0)), Rgb::BLACK);
    let red = CharRun {
        color: Some(clarisworks::Rgb { r: 0xdd, g: 0, b: 0 }),
        ..run(0)
    };
    assert_eq!(
        run_color(&doc, &red),
        Rgb {
            red: 0xdd,
            green: 0,
            blue: 0
        }
    );
}
