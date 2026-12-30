//! The committed synthetic fixtures, built here from the test file builder so they cannot
//! drift: `tests/fixtures/hello.cwk` is the tiny document the rustdoc examples run against
//! (ADR 0036); `tests/fixtures/sample.cwk` is the web viewer's "try a sample" document
//! (ADR 0050), made by this builder and nothing else, so anyone may use it.
//! Regenerate with `CWK_BLESS_FIXTURES=1 cargo test -p clarisworks --test fixture_test`.

mod support;

use clarisworks::{parse, DocumentKind, Encoding, Generation};
use support::{document, text_frame, Run, TextFrameSpec};

/// Resolved at run time: a compile-time `env!` path goes stale when the same build is
/// reused from another checkout (the pre-push hook builds in a temporary worktree).
fn fixture(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("tests/fixtures")
        .join(name)
}

fn hello() -> Vec<u8> {
    let chunk = b"Hello from ClarisWorks.\rA second paragraph.\0".to_vec();
    let spec = TextFrameSpec {
        runs: vec![Run {
            start: 0,
            font: 0,
            face: 0,
            size: 12,
        }],
        ..TextFrameSpec::main(6, vec![&chunk])
    };
    document(6, &[text_frame(&spec)])
}

/// Pieces of the sample: text, face bits (1 bold, 2 italic, 4 underline), point size.
/// One style per paragraph: the HTML writer places each run at its laid-out position, so a
/// style change inside a line shows gaps or overlaps where the browser lacks the metric fonts.
const SAMPLE: &[(&str, u16, u8)] = &[
    ("A sample ClarisWorks document\r", 1, 18),
    ("This file was made by the clarisworks-rs test builder, not by AppleWorks, so anyone may use it.\r", 0, 12),
    ("Everything on this page was read and laid out in your browser by the parser, compiled to WebAssembly.\r", 0, 12),
    ("Nothing was uploaded.\r", 1, 12),
    ("The tabs above show the same file as plain text, facts, PDF, JSON and Markdown.\r", 2, 12),
    ("Drop your own .cwk, .cws or .cwd file on the page to open it.", 4, 12),
];

fn sample() -> Vec<u8> {
    let mut chunk = Vec::new();
    let mut runs = Vec::new();
    for (text, face, size) in SAMPLE {
        let start = u32::try_from(chunk.len()).expect("small");
        runs.push(Run {
            start,
            font: 0,
            face: *face,
            size: *size,
        });
        chunk.extend_from_slice(text.as_bytes());
    }
    chunk.push(0);
    let spec = TextFrameSpec {
        runs,
        ..TextFrameSpec::main(6, vec![&chunk])
    };
    document(6, &[text_frame(&spec)])
}

fn matches_committed(name: &str, built: &[u8]) {
    if std::env::var_os("CWK_BLESS_FIXTURES").is_some() {
        std::fs::write(fixture(name), built).unwrap();
    }
    let committed = std::fs::read(fixture(name)).expect("committed fixture (bless it)");
    assert_eq!(
        committed, built,
        "stale fixture {name}: run with CWK_BLESS_FIXTURES=1"
    );
}

#[test]
fn the_committed_fixture_matches_the_builder() {
    matches_committed("hello.cwk", &hello());
}

#[test]
fn the_committed_sample_matches_the_builder() {
    matches_committed("sample.cwk", &sample());
}

#[test]
fn the_fixture_is_an_appleworks_6_word_processing_document_with_two_paragraphs() {
    let doc = parse(&hello()).unwrap();
    assert_eq!(doc.header.generation, Generation::AppleWorks6);
    assert_eq!(doc.header.kind, DocumentKind::WordProcessing);
    let text = doc.plain_text(Encoding::MacRoman);
    assert!(text.starts_with("Hello from ClarisWorks.\n"), "{text:?}");
    assert!(text.contains("A second paragraph."), "{text:?}");
}

#[test]
fn the_sample_is_a_word_processing_document_with_styled_runs() {
    let doc = parse(&sample()).unwrap();
    assert_eq!(doc.header.kind, DocumentKind::WordProcessing);
    let text = doc.plain_text(Encoding::MacRoman);
    assert!(text.starts_with("A sample ClarisWorks document\n"), "{text:?}");
    assert!(text.contains("Nothing was uploaded."), "{text:?}");
    assert_eq!(text.matches('\n').count(), 5, "{text:?}");
}
