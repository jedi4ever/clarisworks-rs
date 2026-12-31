//! Library entries made from a painting and a picture by ClarisWorks 5.0 itself in the
//! emulator (`tools/emulator/make_library_art.py`, ADR 0075): a paint frame with a diagonal
//! pencil line, then our own version 1 PICT (`make_pict.py`: a black 40 × 20 rectangle, padded
//! to an even length) pasted and added. Ours, so committed (`tests/fixtures/libraries/cw5-paint*`).

use clarisworks::{open, LibraryEntryKind, ObjectKind};

fn fixture(name: &str) -> clarisworks::Document {
    let path = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("run by cargo"))
        .join("tests/fixtures/libraries")
        .join(name);
    open(path).unwrap()
}

#[test]
fn a_painting_entry_is_a_paint_frame_holding_its_bitmap() {
    let doc = fixture("cw5-paint");
    let library = doc.library.as_ref().unwrap();
    assert_eq!(library.entries.len(), 1);
    assert_eq!(library.entries[0].kind, LibraryEntryKind::Painting);
    let ObjectKind::Zone { zone_id, .. } = library.entries[0].object.kind else {
        panic!("a paint frame");
    };
    let bitmap = doc
        .bitmaps
        .iter()
        .find(|b| b.zone_id == zone_id)
        .expect("its bitmap");
    let rgba = bitmap.to_rgba();
    let dark = rgba.chunks(4).filter(|p| p[0] < 128).count();
    assert!(dark > 30 && dark < 200, "a pencil line: {dark} dark pixels");
}

#[test]
fn a_picture_entry_keeps_the_pasted_picture_as_it_was() {
    let doc = fixture("cw5-paint-picture");
    let library = doc.library.as_ref().unwrap();
    let kinds: Vec<LibraryEntryKind> = library.entries.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [LibraryEntryKind::Painting, LibraryEntryKind::Picture]);
    let ObjectKind::Picture {
        data_offset: Some(at),
    } = library.entries[1].object.kind
    else {
        panic!("a picture object with its data");
    };
    let path = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("run by cargo"))
        .join("tests/fixtures/libraries/cw5-paint-picture");
    let bytes = std::fs::read(path).unwrap();
    // A 32-bit length, then (where the object points) the picture byte for byte: size word,
    // frame 0,0-20,40, version 1.
    let pict = &bytes[at - 4..at + 14];
    assert_eq!(pict[..4], [0, 0, 0, 0x22]);
    assert_eq!(
        pict[4..],
        [0, 0x22, 0, 0, 0, 0, 0, 0x14, 0, 0x28, 0x11, 0x01, 0x01, 0]
    );
    assert_eq!(
        (library.entries[1].bounds.right - library.entries[1].bounds.left),
        40.0
    );
}
