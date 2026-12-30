//! The JavaScript exports, run as WebAssembly in headless Chrome by wasm-bindgen-test
//! (`make e2e`, ADR 0053). Native `cargo test` compiles nothing here.
#![cfg(target_arch = "wasm32")]

use clarisworks_wasm::{
    parse_to_json, plain_text, render_html, render_markdown, render_pdf, render_svg, ViewerDocument,
};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// The synthetic fixture the rustdoc examples use (two paragraphs of word processing).
const HELLO: &[u8] = include_bytes!("../../clarisworks/tests/fixtures/hello.cwk");

#[wasm_bindgen_test]
fn parse_to_json_reads_the_kind_and_refuses_junk() {
    let json = parse_to_json(HELLO).unwrap();
    assert!(json.contains("\"WordProcessing\""), "{json}");
    assert!(parse_to_json(b"not a ClarisWorks file").is_err());
}

#[wasm_bindgen_test]
fn plain_text_is_the_documents_text() {
    assert_eq!(
        plain_text(HELLO, "auto").unwrap(),
        "Hello from ClarisWorks.\nA second paragraph."
    );
}

#[wasm_bindgen_test]
fn render_pdf_makes_a_complete_pdf() {
    let pdf = render_pdf(HELLO, "auto").unwrap();
    assert!(pdf.starts_with(b"%PDF-") && pdf.windows(5).any(|w| w == b"%%EOF"));
}

#[wasm_bindgen_test]
fn render_html_svg_and_markdown_carry_the_text() {
    let html = render_html(HELLO, "auto").unwrap();
    assert!(html.contains("<section class=\"page\"") && html.contains("Hello from ClarisWorks."));
    let pages = render_svg(HELLO, "auto").unwrap();
    assert_eq!(pages.len(), 1);
    assert!(
        pages[0].starts_with("<svg") || pages[0].starts_with("<?xml"),
        "{}",
        &pages[0][..40]
    );
    assert!(render_markdown(HELLO, "auto")
        .unwrap()
        .contains("Hello from ClarisWorks."));
}

#[wasm_bindgen_test]
fn the_viewer_document_counts_draws_and_describes_its_pages() {
    let doc = ViewerDocument::new(HELLO, "hello.cwk").unwrap();
    assert_eq!(doc.page_count("auto").unwrap(), 1);
    assert!(doc.page_svg("auto", 1).unwrap().starts_with("<svg"));
    assert!(doc.page_svg("auto", 2).is_err());
    let info = doc.document_info("auto").unwrap();
    assert!(
        info.contains("\"pages\":1") && info.contains("\"words\":6"),
        "{info}"
    );
}
