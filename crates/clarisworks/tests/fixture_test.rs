//! `tests/fixtures/hello.cwk` is the tiny synthetic document the rustdoc examples run
//! against (ADR 0036). It is built here from the test file builder and must not drift.
//! Regenerate with `CWK_BLESS_FIXTURES=1 cargo test -p clarisworks --test fixture_test`.

mod support;

use clarisworks::{parse, DocumentKind, Encoding, Generation};
use support::{document, text_frame, Run, TextFrameSpec};

/// Resolved at run time: a compile-time `env!` path goes stale when the same build is
/// reused from another checkout (the pre-push hook builds in a temporary worktree).
fn fixture() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("tests/fixtures/hello.cwk")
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

#[test]
fn the_committed_fixture_matches_the_builder() {
    let built = hello();
    if std::env::var_os("CWK_BLESS_FIXTURES").is_some() {
        std::fs::write(fixture(), &built).unwrap();
    }
    let committed = std::fs::read(fixture()).expect("tests/fixtures/hello.cwk (bless it)");
    assert_eq!(committed, built, "stale fixture: run with CWK_BLESS_FIXTURES=1");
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
