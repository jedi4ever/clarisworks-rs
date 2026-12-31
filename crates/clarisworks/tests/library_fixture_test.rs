//! The committed synthetic clip-art library `tests/fixtures/libraries/builder-shapes`, built
//! here from the library builder (`support::library`, mirroring `docs/format/libraries.md`)
//! so it cannot drift: the CLI tests and the docs run against it. Regenerate with
//! `CWK_BLESS_FIXTURES=1 cargo test -p clarisworks --test library_fixture_test`.

mod support;

use clarisworks::{open, LibraryEntryKind};
use support::graphics::{record, RecordSpec};
use support::library::{library, EntrySpec};

fn fixture() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("tests/fixtures/libraries/builder-shapes")
}

/// A rectangle, a filled oval, a text box and a group of two shapes.
fn builder_shapes() -> Vec<u8> {
    let mut oval = RecordSpec::new(5, [0.0, 0.0, 60.0, 90.0]);
    oval.fill_color = 4;
    oval.fill_pattern = 1;
    let pair = vec![
        record(5, &RecordSpec::new(3, [0.0, 0.0, 30.0, 30.0])),
        record(5, &RecordSpec::new(5, [20.0, 20.0, 50.0, 50.0])),
    ];
    library(&[
        EntrySpec::shape(b"Rectangle", 3, [10.0, 10.0, 50.0, 110.0]),
        EntrySpec {
            name: b"Filled oval".to_vec(),
            object: oval,
            zones: vec![],
        },
        EntrySpec::text(
            b"Text box",
            2,
            [100.0, 0.0, 130.0, 160.0],
            b"Hello from a library",
        ),
        EntrySpec::group(b"Two shapes", 3, [200.0, 0.0, 250.0, 50.0], &pair),
    ])
}

#[test]
fn the_committed_library_matches_the_builder() {
    let built = builder_shapes();
    if std::env::var_os("CWK_BLESS_FIXTURES").is_some() {
        std::fs::create_dir_all(fixture().parent().unwrap()).unwrap();
        std::fs::write(fixture(), &built).unwrap();
    }
    let committed = std::fs::read(fixture()).expect("committed fixture (bless it)");
    assert_eq!(committed, built, "stale fixture: run with CWK_BLESS_FIXTURES=1");
}

#[test]
fn the_library_opens_with_four_named_entries() {
    use LibraryEntryKind::{Drawing, Shape, Text};
    let doc = open(fixture()).unwrap();
    let library = doc.library.as_ref().unwrap();
    let kinds: Vec<LibraryEntryKind> = library.entries.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [Shape, Shape, Text, Drawing]);
    assert_eq!(doc.library_entry_objects(3).len(), 3);
    assert!(doc.text().contains("Text box\nHello from a library"));
}
