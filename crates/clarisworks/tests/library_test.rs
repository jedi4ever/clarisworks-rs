//! ClarisWorks 5 clip-art libraries (`docs/format/libraries.md`): signature, entries in
//! palette order with their names, kinds and bounds, fonts without an end table, the text
//! listing and the caps.

mod support;

use clarisworks::{
    parse, parse_with, probe, probe_kind, DocumentKind, Encoding, FileKind, LibraryEntryKind, LimitKind,
    LimitedParseError, Limits, ObjectKind, ParseError,
};
use support::graphics::{record, RecordSpec};
use support::library::{library, library_with_names, three_entries, EntrySpec};

#[test]
fn probe_tells_a_library_from_a_document() {
    let bytes = library(&three_entries());
    assert!(probe(&bytes));
    assert_eq!(probe_kind(&bytes), Some(FileKind::Library));
    let doc = support::header(5, 1, 400);
    assert_eq!(
        probe_kind(&doc),
        Some(FileKind::Document(DocumentKind::WordProcessing))
    );
    assert_eq!(probe_kind(b"%PDF-1.7"), None);
}

#[test]
fn reads_the_entries_in_palette_order_with_names_kinds_and_bounds() {
    let doc = parse(&library(&three_entries())).unwrap();
    assert!(doc.is_library());
    assert_eq!(doc.header.kind, DocumentKind::Drawing);
    let lib = doc.library.as_ref().expect("a library");
    assert_eq!(&lib.creator, b"BOBO");
    assert_eq!(lib.shown, b"Box");
    let names: Vec<&[u8]> = lib.entries.iter().map(|e| e.name.as_slice()).collect();
    assert_eq!(names, [&b"Box"[..], b"Ball", b"Caption"]);
    let kinds: Vec<LibraryEntryKind> = lib.entries.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        [
            LibraryEntryKind::Shape,
            LibraryEntryKind::Shape,
            LibraryEntryKind::Text
        ]
    );
    let first = &lib.entries[0];
    assert_eq!(
        (first.bounds.left, first.bounds.top, first.bounds.width()),
        (20.0, 10.0, 100.0)
    );
    assert_eq!(first.object.kind, ObjectKind::Rectangle);
    assert_eq!(lib.entries[1].name_text(Encoding::MacRoman), "Ball");
}

#[test]
fn fonts_come_from_the_style_lists_after_the_header() {
    let doc = parse(&library(&three_entries())).unwrap();
    assert_eq!(doc.fonts.len(), 1);
    assert_eq!(doc.font_name(0), Some(&b"Helvetica"[..]));
    assert!(doc.page.is_none() && doc.summary.is_none());
}

#[test]
fn a_group_entry_brings_its_objects_placed_from_the_entry_corner() {
    let inner = vec![
        record(5, &RecordSpec::new(3, [0.0, 0.0, 10.0, 10.0])),
        record(5, &RecordSpec::new(5, [20.0, 30.0, 40.0, 50.0])),
    ];
    let entries = vec![
        EntrySpec::shape(b"Box", 3, [10.0, 20.0, 60.0, 120.0]),
        EntrySpec::group(b"Pair", 2, [500.0, 100.0, 540.0, 150.0], &inner),
    ];
    let doc = parse(&library(&entries)).unwrap();
    let lib = doc.library.as_ref().unwrap();
    assert_eq!(lib.entries[1].kind, LibraryEntryKind::Drawing);
    let objects = doc.library_entry_objects(1);
    assert_eq!(objects.len(), 3, "the group and its two objects");
    assert_eq!((objects[0].bounds.left, objects[0].bounds.top), (0.0, 0.0));
    let oval = &objects[2];
    assert_eq!((oval.bounds.left, oval.bounds.top), (30.0, 20.0));
    assert_eq!(doc.library_entry_objects(7).len(), 0);
}

#[test]
fn a_name_list_of_another_length_leaves_the_names_empty() {
    let entries = three_entries();
    let doc = parse(&library_with_names(&entries, &[b"Only one"])).unwrap();
    let lib = doc.library.as_ref().unwrap();
    assert_eq!(lib.entries.len(), 3);
    assert!(lib.entries.iter().all(|e| e.name.is_empty()));
}

#[test]
fn plain_text_lists_each_name_and_the_text_entries_text() {
    let doc = parse(&library(&three_entries())).unwrap();
    assert_eq!(
        doc.plain_text(Encoding::MacRoman),
        "Box\n\nBall\n\nCaption\nHello library"
    );
}

#[test]
fn the_entry_cap_refuses_a_longer_library() {
    let bytes = library(&three_entries());
    let mut limits = Limits::default();
    limits.max_library_entries = 2;
    match parse_with(&bytes, &limits) {
        Err(LimitedParseError::Limit(err)) => assert_eq!(err.kind, LimitKind::LibraryEntries),
        other => panic!("expected the entry cap, got {other:?}"),
    }
    limits.max_library_entries = 3;
    assert!(parse_with(&bytes, &limits).is_ok());
}

#[test]
fn only_generation_5_carries_the_library_signature() {
    let mut bytes = library(&three_entries());
    bytes[0] = 6;
    assert_eq!(parse(&bytes).unwrap_err(), ParseError::NotClarisWorks);
    assert_eq!(probe_kind(&bytes), None);
}

#[test]
fn a_document_is_not_a_library() {
    let doc = parse(&support::header(5, 0, 600)).unwrap();
    assert!(!doc.is_library() && doc.library.is_none());
    assert_eq!(doc.library_entry_objects(0).len(), 0);
    assert!(doc.library_entry(0).is_none() && doc.library_sheet().is_none());
}

#[test]
fn kinds_have_lower_case_names() {
    use LibraryEntryKind::{Drawing, Other, Painting, Picture, Shape, Text};
    let names: Vec<&str> = [Drawing, Shape, Picture, Painting, Text, Other]
        .map(LibraryEntryKind::name)
        .to_vec();
    assert_eq!(
        names,
        ["drawing", "shape", "picture", "painting", "text", "other"]
    );
}

#[test]
fn a_library_whose_lists_do_not_chain_has_no_styles_or_entries() {
    let mut bytes = support::library::library_header(b"");
    bytes.extend_from_slice(&[0xff; 64]);
    if let Ok(doc) = parse(&bytes) {
        assert!(doc.library.is_none_or(|l| l.entries.is_empty()));
        assert_eq!(doc.fonts.len(), 0);
    }
}
