mod support;

use clarisworks::{parse_header, DocumentKind, Generation, ParseError};

#[test]
fn recognises_every_generation_and_its_kind_offset() {
    let cases = [
        (1, Generation::ClarisWorks1),
        (2, Generation::ClarisWorks2To3),
        (3, Generation::ClarisWorks2To3),
        (4, Generation::ClarisWorks4),
        (5, Generation::ClarisWorks5),
        (6, Generation::AppleWorks6),
    ];
    for (byte, generation) in cases {
        let bytes = support::header(byte, 2, 300);
        let header = parse_header(&bytes).expect("header");
        assert_eq!(header.generation, generation, "generation byte {byte}");
        assert_eq!(header.kind, DocumentKind::Spreadsheet, "generation byte {byte}");
    }
}

#[test]
fn maps_all_kind_values() {
    let kinds = [
        (0, DocumentKind::Drawing),
        (1, DocumentKind::WordProcessing),
        (2, DocumentKind::Spreadsheet),
        (3, DocumentKind::Database),
        (4, DocumentKind::Painting),
        (5, DocumentKind::Presentation),
        (9, DocumentKind::Unknown(9)),
    ];
    for (value, kind) in kinds {
        let bytes = support::header(6, value, 300);
        assert_eq!(parse_header(&bytes).unwrap().kind, kind);
    }
}

#[test]
fn rejects_files_without_the_bobo_signature() {
    let mut bytes = support::header(5, 1, 300);
    bytes[4..8].copy_from_slice(b"ABCD");
    assert_eq!(parse_header(&bytes), Err(ParseError::NotClarisWorks));
}

#[test]
fn rejects_unknown_generations() {
    for byte in [0u8, 7, 0x42] {
        let bytes = support::header(byte, 1, 300);
        assert_eq!(parse_header(&bytes), Err(ParseError::UnknownGeneration(byte)));
    }
}

#[test]
fn reports_truncated_headers_without_panicking() {
    let bytes = support::header(6, 1, 300);
    for len in 0..279 {
        assert!(parse_header(&bytes[..len]).is_err(), "length {len}");
    }
}
