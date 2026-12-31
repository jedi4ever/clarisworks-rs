//! What the error types say: every `ParseError`, `LimitExceeded` and `open::Error` message
//! and the `source` chain a caller walks to find the cause.

use clarisworks::{parse_header, parse_with, Error, LimitKind, LimitedParseError, Limits, ParseError};
use std::error::Error as _;

#[test]
fn parse_errors_say_what_is_wrong_with_the_header() {
    let mut bytes = vec![0u8; 300];
    bytes[0] = 9;
    bytes[4..8].copy_from_slice(b"BOBO");
    let unknown = parse_header(&bytes).unwrap_err();
    assert_eq!(unknown, ParseError::UnknownGeneration(9));
    assert_eq!(unknown.to_string(), "unknown generation byte 9");
    assert_eq!(
        parse_header(&[0u8; 300]).unwrap_err().to_string(),
        "missing the BOBO signature"
    );
    let truncated = parse_header(b"\x05").unwrap_err();
    assert!(
        matches!(truncated, ParseError::Truncated { available: 1, .. }),
        "{truncated:?}"
    );
    assert!(
        truncated.to_string().starts_with("file is truncated: needs "),
        "{truncated}"
    );
}

#[test]
fn every_limit_names_its_resource_the_cap_and_the_value_reached() {
    let none = zero_limits();
    let cases = [
        (LimitKind::FileBytes, "file too large"),
        (LimitKind::TextFrames, "too many text frames"),
        (LimitKind::TextBytes, "too much text"),
        (LimitKind::Pictures, "too many pictures"),
        (LimitKind::GraphicObjects, "too many graphic objects"),
        (LimitKind::QuickTimePixels, "QuickTime image too large"),
        (LimitKind::Marks, "too many marks"),
        (LimitKind::LibraryEntries, "too many library entries"),
    ];
    for (kind, what) in cases {
        let err = none.check(kind, 7).unwrap_err();
        assert_eq!(err.to_string(), format!("{what}: limit 0, reached 7"));
    }
}

fn zero_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_file_bytes = 0;
    limits.max_text_frames = 0;
    limits.max_text_bytes = 0;
    limits.max_pictures = 0;
    limits.max_graphic_objects = 0;
    limits.max_quicktime_pixels = 0;
    limits.max_marks = 0;
    limits.max_library_entries = 0;
    limits
}

#[test]
fn open_errors_keep_the_cause_as_their_source() {
    let io = Error::from(std::io::Error::new(std::io::ErrorKind::NotFound, "gone"));
    assert_eq!(io.to_string(), "cannot read the file: gone");
    assert_eq!(io.source().unwrap().to_string(), "gone");

    let parse = Error::from(LimitedParseError::Parse(ParseError::NotClarisWorks));
    assert_eq!(parse.to_string(), "missing the BOBO signature");
    assert_eq!(parse.source().unwrap().to_string(), "missing the BOBO signature");

    let limited = parse_with(&[0u8; 64], &zero_limits()).unwrap_err();
    assert!(matches!(limited, LimitedParseError::Limit(_)), "{limited:?}");
    let limit = Error::from(limited);
    assert!(matches!(limit, Error::Limit(_)), "{limit:?}");
    assert_eq!(limit.to_string(), "file too large: limit 0, reached 64");
    assert_eq!(limit.source().unwrap().to_string(), limit.to_string());
}
