//! Clip-art libraries made by ClarisWorks 5.0 itself in the emulator
//! (`tools/emulator/make_libraries.py`), one change apart: a rectangle, plus an oval, the
//! oval renamed "Ball", plus a text box, plus a group of all three. Ours, so committed
//! (`tests/fixtures/libraries/cw5-*`); they pin the facts of `docs/format/libraries.md`.

use clarisworks::{open, probe_kind, FileKind, LibraryEntryKind};

fn fixture(name: &str) -> clarisworks::Document {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/libraries")
        .join(name);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(probe_kind(&bytes), Some(FileKind::Library), "{name}");
    open(path).unwrap()
}

fn names(doc: &clarisworks::Document) -> Vec<String> {
    let library = doc.library.as_ref().unwrap();
    library
        .entries
        .iter()
        .map(|e| e.name_text(doc.encoding()))
        .collect()
}

#[test]
fn each_add_appends_a_named_entry_in_palette_order() {
    assert_eq!(names(&fixture("cw5-rect")), ["Object 1"]);
    assert_eq!(names(&fixture("cw5-rect-oval")), ["Object 1", "Object 2"]);
    assert_eq!(names(&fixture("cw5-renamed")), ["Object 1", "Ball"]);
    assert_eq!(names(&fixture("cw5-text")), ["Object 1", "Ball", "Object 3"]);
    assert_eq!(
        names(&fixture("cw5-group")),
        ["Object 1", "Ball", "Object 3", "Object 4"]
    );
}

#[test]
fn entries_keep_their_kind_and_content() {
    use LibraryEntryKind::{Drawing, Shape, Text};
    let doc = fixture("cw5-group");
    let library = doc.library.as_ref().unwrap();
    let kinds: Vec<LibraryEntryKind> = library.entries.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [Shape, Shape, Text, Drawing]);
    assert_eq!(library.creator, *b"BOBO");
    assert_eq!(doc.library_entry_text(2, doc.encoding()), "Hello library");
    // The group holds the rectangle, the oval and the text box.
    assert_eq!(doc.library_entry_objects(3).len(), 4);
    assert_eq!(
        doc.text(),
        "Object 1\n\nBall\n\nObject 3\nHello library\n\nObject 4\nHello library"
    );
}

#[test]
fn the_header_names_the_entry_the_palette_showed() {
    assert_eq!(fixture("cw5-rect-oval").library.unwrap().shown, b"Object 2");
    assert_eq!(fixture("cw5-renamed").library.unwrap().shown, b"Ball");
    assert_eq!(fixture("cw5-group").library.unwrap().shown, b"Object 4");
}
