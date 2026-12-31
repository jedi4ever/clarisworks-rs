//! The viewers' facts JSON (ADR 0060, ADR 0065): the summary fields, the encoding `auto`
//! picks, the product that saved the file and the font names the info pane lists.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, FontName};
use clarisworks_render::{viewer_info_json, viewer_summary_json};
use serde_json::Value;
use support::summary::file_with_summary;
use support::{document, header, text_frame, TextFrameSpec};

fn summary(doc: &Document) -> Value {
    serde_json::from_str(&viewer_summary_json(doc)).unwrap()
}

fn info(doc: &Document) -> Value {
    serde_json::from_str(&viewer_info_json(doc, Encoding::MacRoman, 1)).unwrap()
}

/// A word-processing document of `generation` whose body is `text`.
fn letter(generation: u8, text: &[u8]) -> Document {
    let mut body = text.to_vec();
    body.push(0);
    parse(&document(
        generation,
        &[text_frame(&TextFrameSpec::main(generation, vec![&body]))],
    ))
    .unwrap()
}

#[test]
fn the_summary_keeps_set_fields_on_one_line() {
    let file = file_with_summary(5, [b"Big\rDeal", b"", b"two\nlines", b"Ann", b"", b""]);
    let facts = summary(&parse(&file).unwrap());
    let fields = facts["summary"].as_object().unwrap();
    // In the file's order (serde_json's `preserve_order`, on in clarisworks-render itself).
    let names: Vec<&str> = fields.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        ["title", "description", "author"],
        "empty fields are left out, the rest keep the file's order"
    );
    assert_eq!(fields["title"], "Big Deal");
    assert_eq!(fields["description"], "two lines");
    assert_eq!(fields["author"], "Ann");
    assert_eq!(facts["generation"], "ClarisWorks5");
    assert_eq!(facts["detected_encoding"], "mac-roman");
    assert_eq!(facts["counts"]["tables"], 0);
}

#[test]
fn a_file_without_a_summary_has_an_empty_one() {
    let facts = summary(&parse(&header(6, 1, 600)).unwrap());
    assert_eq!(facts["summary"], serde_json::json!({}));
    assert_eq!(facts["kind"], "WordProcessing");
    assert_eq!(facts["counts"]["pictures"], 0);
}

#[test]
fn the_encoding_auto_picks_is_named_as_the_selector_names_it() {
    let windows = letter(5, b"caf\xe9 cr\xe8me br\xfbl\xe9e");
    assert_eq!(summary(&windows)["detected_encoding"], "windows-1252");
    let mut japanese = letter(5, b"\x81\x73\x8e\xd0\x96\xbc\x81\x74 FAX");
    assert_eq!(
        summary(&japanese)["detected_encoding"],
        "mac-roman",
        "no Japanese font yet"
    );
    japanese.fonts.push(FontName {
        id: 0x4000,
        script: 2,
        name: b"Osaka".to_vec(),
    });
    assert_eq!(summary(&japanese)["detected_encoding"], "shift-jis");
}

#[test]
fn the_version_names_the_product_that_saved_the_file() {
    let cases: [(u8, &str); 6] = [
        (1, "ClarisWorks 1"),
        (2, "ClarisWorks 2"),
        (3, "ClarisWorks 3"),
        (4, "ClarisWorks 4"),
        (5, "ClarisWorks 5 or AppleWorks 5"),
        (6, "AppleWorks 6"),
    ];
    for (generation, product) in cases {
        let doc = parse(&header(generation, 0, 600)).unwrap();
        assert_eq!(info(&doc)["version"], product, "version byte {generation}");
    }
}

#[test]
fn the_creator_platform_and_pronom_id_are_facts_too() {
    let mut bytes = header(6, 1, 600);
    bytes[8..12].copy_from_slice(&[5, 2, 0x99, 0]);
    bytes[400..408].copy_from_slice(&[0, 0x18, 0, 2, b'!', b'M', b'O', b'L']);
    let facts = info(&parse(&bytes).unwrap());
    assert_eq!(facts["created_by"], "ClarisWorks 5 or AppleWorks 5, Windows");
    assert_eq!(facts["pronom"], "fmt/749");
    let facts = info(&parse(&header(4, 0, 600)).unwrap());
    assert_eq!(facts["created_by"], serde_json::Value::Null);
    assert_eq!(facts["pronom"], "fmt/738");
    // A Mac tag, and a file without a tag.
    bytes[404..408].copy_from_slice(b"LOM!");
    assert_eq!(
        info(&parse(&bytes).unwrap())["created_by"],
        "ClarisWorks 5 or AppleWorks 5, Mac"
    );
    bytes[401] = 0x19;
    assert_eq!(
        info(&parse(&bytes).unwrap())["created_by"],
        "ClarisWorks 5 or AppleWorks 5"
    );
}

#[test]
fn blank_font_names_take_the_classic_font_numbers_name_once() {
    let mut doc = letter(6, b"Hello");
    let font = |id: u16, name: &[u8]| FontName {
        id,
        script: 2,
        name: name.to_vec(),
    };
    doc.fonts = vec![
        font(3, b"  "),         // Geneva by number
        font(21, b"Helvetica"), // as stored
        font(1, b""),           // Geneva again: listed once
        font(999, b""),         // no name and no classic number: left out
        font(22, b" Courier "), // trimmed
        font(21, b"Helvetica"),
    ];
    let names = info(&doc)["fonts"].clone();
    assert_eq!(names, serde_json::json!(["Geneva", "Helvetica", "Courier"]));
    assert_eq!(info(&doc)["words"], 1);
    assert_eq!(info(&doc)["characters"], 5);
}
