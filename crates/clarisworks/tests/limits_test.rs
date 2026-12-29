mod support;

use clarisworks::{parse, parse_with, probe, LimitKind, LimitedParseError, Limits};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::pict::{embedded, pict_v2};
use support::{document, text_frame, TextFrameSpec};

/// A frame whose only chunk holds another frame (plus the final NUL), `depth` times.
/// Every level passes the chained checks, so a plain scan copies the inner bytes again
/// at each level: the quadratic case the text budget exists for.
fn nested_frames(depth: usize) -> Vec<u8> {
    let mut inner = text_frame(&TextFrameSpec::main(5, vec![b"x\0"]));
    for _ in 1..depth {
        let mut chunk = inner.clone();
        chunk.push(0);
        inner = text_frame(&TextFrameSpec::main(5, vec![&chunk]));
    }
    document(5, &[inner])
}

fn limit_of(result: Result<clarisworks::Document, LimitedParseError>) -> LimitKind {
    match result {
        Err(LimitedParseError::Limit(exceeded)) => exceeded.kind,
        other => panic!("expected a limit error, got {other:?}"),
    }
}

#[test]
fn default_limits_give_the_same_document_as_parse() {
    let bytes = nested_frames(3);
    let limited = parse_with(&bytes, &Limits::default()).expect("within limits");
    assert_eq!(limited, parse(&bytes).unwrap());
    assert_eq!(limited.text_frames.len(), 3);
}

#[test]
fn refuses_files_larger_than_the_file_limit() {
    let bytes = nested_frames(1);
    let mut limits = Limits::default();
    limits.max_file_bytes = bytes.len() - 1;
    assert_eq!(limit_of(parse_with(&bytes, &limits)), LimitKind::FileBytes);
}

#[test]
fn default_file_limit_admits_photo_heavy_documents() {
    // AppleWorks 6 documents with embedded photos reach about 100 MB.
    assert!(Limits::default().max_file_bytes >= 256 << 20);
}

#[test]
fn stops_at_the_text_frame_limit() {
    let mut limits = Limits::default();
    limits.max_text_frames = 2;
    assert_eq!(
        limit_of(parse_with(&nested_frames(3), &limits)),
        LimitKind::TextFrames
    );
}

#[test]
fn bounds_the_text_copied_by_nested_frames() {
    let bytes = nested_frames(4);
    let outer_text = parse(&bytes).unwrap().text_frames[0].text.len();
    let mut limits = Limits::default();
    limits.max_text_bytes = outer_text;
    assert_eq!(limit_of(parse_with(&bytes, &limits)), LimitKind::TextBytes);
}

#[test]
fn stops_at_the_picture_limit() {
    let mut bytes = support::header(5, 0, 600);
    for _ in 0..3 {
        bytes.extend_from_slice(&embedded(&pict_v2(4, 4)));
        bytes.extend_from_slice(&[0, 0, 0, 0]);
    }
    assert_eq!(parse_with(&bytes, &Limits::default()).unwrap().pictures.len(), 3);
    let mut limits = Limits::default();
    limits.max_pictures = 2;
    assert_eq!(limit_of(parse_with(&bytes, &limits)), LimitKind::Pictures);
}

#[test]
fn stops_at_the_graphic_object_limit() {
    let records: Vec<Vec<u8>> = [0.0f32, 10.0, 20.0]
        .iter()
        .map(|top| record(5, &RecordSpec::new(3, [0.0, *top, 5.0, top + 5.0])))
        .collect();
    let mut bytes = support::header(5, 0, 512);
    bytes.extend_from_slice(&graphics_zone(5, 1, &records));
    assert_eq!(
        parse_with(&bytes, &Limits::default()).unwrap().graphics[0]
            .objects
            .len(),
        3
    );
    let mut limits = Limits::default();
    limits.max_graphic_objects = 2;
    assert_eq!(limit_of(parse_with(&bytes, &limits)), LimitKind::GraphicObjects);
}

#[test]
fn header_errors_pass_through() {
    let result = parse_with(b"not a document at all", &Limits::default());
    assert!(matches!(result, Err(LimitedParseError::Parse(_))));
}

#[test]
fn unlimited_accepts_what_default_accepts() {
    let bytes = nested_frames(3);
    assert_eq!(
        parse_with(&bytes, &Limits::unlimited()).unwrap(),
        parse(&bytes).unwrap()
    );
}

#[test]
fn limit_errors_say_what_was_exceeded() {
    let mut limits = Limits::default();
    limits.max_text_frames = 1;
    let message = parse_with(&nested_frames(2), &limits).unwrap_err().to_string();
    assert_eq!(message, "too many text frames: limit 1, reached 2");
}

#[test]
fn probe_reads_only_the_header() {
    assert!(probe(&support::header(6, 1, 300)));
    assert!(!probe(b"\x05\x00\x00\x00XXXX"));
    assert!(!probe(&[]));
}
