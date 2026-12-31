//! Who made a file: the version that saved it (bytes 0–3), the version that created it
//! (bytes 8–11, generations 5–6), the platform (the header block's `LOM!` tag, written
//! `!MOL` by Windows ClarisWorks) and the PRONOM format id. `docs/format/header.md`.

mod support;

use clarisworks::{parse, parse_header, product_name, DocumentKind, Platform};

/// A generation `generation` document of `kind` with `created` at bytes 8–11 and the
/// platform tag (preceded by its constant `00 18 00 02`) in the header area.
fn made_by(generation: u8, kind: u8, created: [u8; 4], tag: [u8; 4]) -> Vec<u8> {
    let mut bytes = support::header(generation, kind, 512);
    bytes[8..12].copy_from_slice(&created);
    bytes[391..399].copy_from_slice(&[0, 0x18, 0, 2, tag[0], tag[1], tag[2], tag[3]]);
    bytes.extend_from_slice(&support::text_frame(&support::TextFrameSpec::main(
        generation,
        vec![b"x\0"],
    )));
    bytes
}

#[test]
fn a_windows_file_converted_to_appleworks_6_keeps_its_creator_and_platform() {
    let doc = parse(&made_by(6, 1, [5, 2, 0x99, 0], *b"!MOL")).unwrap();
    assert_eq!(doc.origin.saved_version, [6, 7, 0xe1, 0]);
    assert_eq!(doc.origin.created_version, Some([5, 2, 0x99, 0]));
    assert_eq!(doc.origin.platform, Some(Platform::Windows));
    let doc = parse(&made_by(5, 0, [4, 2, 0x76, 0], *b"LOM!")).unwrap();
    assert_eq!(doc.origin.created_version, Some([4, 2, 0x76, 0]));
    assert_eq!(doc.origin.platform, Some(Platform::Mac));
}

#[test]
fn generations_1_to_4_store_no_creator_and_no_tag() {
    let doc = parse(&made_by(4, 1, [0, 1, 0, 0x58], *b"LOM!")).unwrap();
    assert_eq!(doc.origin.created_version, None);
    assert_eq!(doc.origin.platform, None);
    // A tag without its `00 18 00 02` prefix, or a zero creator, is not read.
    let mut bytes = made_by(5, 1, [0; 4], *b"LOM!");
    bytes[392] = 0x19;
    let doc = parse(&bytes).unwrap();
    assert_eq!((doc.origin.created_version, doc.origin.platform), (None, None));
}

#[test]
fn product_names_follow_the_generation_byte() {
    assert_eq!(product_name(2), Some("ClarisWorks 2"));
    assert_eq!(product_name(3), Some("ClarisWorks 3"));
    assert_eq!(product_name(5), Some("ClarisWorks 5 or AppleWorks 5"));
    assert_eq!(product_name(6), Some("AppleWorks 6"));
    assert_eq!(product_name(7), None);
}

#[test]
fn pronom_ids_by_generation_and_kind() {
    let id = |generation: u8, kind: u8| {
        parse_header(&support::header(generation, kind, 300))
            .unwrap()
            .pronom_id()
    };
    assert_eq!(id(1, 1), Some("fmt/736"));
    assert_eq!(id(2, 0), Some("fmt/845"));
    assert_eq!(id(3, 4), Some("fmt/849"));
    assert_eq!(id(2, 9), Some("fmt/737"));
    assert_eq!(id(4, 3), Some("fmt/741"));
    assert_eq!(id(5, 1), Some("fmt/744"));
    assert_eq!(id(6, 2), Some("fmt/750"));
    assert_eq!(id(6, 5), Some("fmt/753"));
    assert_eq!(id(5, 5), None);
    assert_eq!(id(4, 9), None);
    let header = parse_header(&support::header(6, 5, 300)).unwrap();
    assert_eq!(header.kind, DocumentKind::Presentation);
}
