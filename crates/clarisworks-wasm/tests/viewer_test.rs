//! The static web viewer's API (`OpenedDocument`), natively: one parse, every tab.
#![cfg(feature = "pdf")]

use clarisworks_wasm::viewer::{markdown_preview, OpenedDocument};

fn minimal_header() -> Vec<u8> {
    let mut bytes = vec![0u8; 300];
    bytes[0] = 6;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = 1;
    bytes
}

#[test]
fn opens_a_header_only_file_and_serves_every_tab() {
    let doc = OpenedDocument::open(&minimal_header(), "letter.cwk").unwrap();
    let summary: serde_json::Value = serde_json::from_str(&doc.summary_json()).unwrap();
    assert_eq!(summary["generation"], "AppleWorks6");
    assert_eq!(summary["kind"], "WordProcessing");
    assert_eq!(summary["counts"]["tables"], 0);
    assert_eq!(summary["counts"]["pictures"], 0);
    assert_eq!(summary["detected_encoding"], "mac-roman");
    assert!(doc.json().unwrap().contains("\"AppleWorks6\""));
    assert_eq!(doc.text("auto").unwrap(), "");
    assert_eq!(doc.markdown("auto").unwrap(), "");
    assert!(doc.html("auto", true).unwrap().contains("class=\"page\""));
    assert!(doc.html("auto", false).unwrap().contains("class=\"page\""));
    assert!(doc.pdf("auto").unwrap().starts_with(b"%PDF-"));
    assert_eq!(doc.tables("auto").unwrap().len(), 0);
    assert_eq!(doc.pictures().len(), 0);
    assert_eq!(doc.stem(), "letter");
}

#[test]
fn svg_gives_one_page_per_layout_page_as_render_svg_does() {
    let doc = OpenedDocument::open(&minimal_header(), "letter.cwk").unwrap();
    let pages = doc.svg("auto").unwrap();
    assert_eq!(pages.len(), 1);
    assert!(
        pages[0].starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "{}",
        pages[0]
    );
    let parsed = clarisworks::parse(&minimal_header()).unwrap();
    assert_eq!(
        pages,
        clarisworks_render::render_svg(&parsed, clarisworks::Encoding::MacRoman)
    );
    assert!(doc.svg("ebcdic").is_err());
}

#[test]
fn refuses_bad_input_and_unknown_encodings() {
    assert!(OpenedDocument::open(b"not a cwk file", "x").is_err());
    let doc = OpenedDocument::open(&minimal_header(), "x").unwrap();
    assert!(doc.text("ebcdic").is_err());
    assert!(doc.html("ebcdic", true).is_err());
    assert!(doc.pdf("ebcdic").is_err());
}

#[test]
fn every_truncation_of_a_header_only_file_is_an_error_or_a_document() {
    let bytes = minimal_header();
    for len in 0..bytes.len() {
        let _ = OpenedDocument::open(&bytes[..len], "x");
    }
}

#[test]
fn date_fields_use_the_clock_the_page_sets() {
    let mut doc = OpenedDocument::open(&minimal_header(), "x").unwrap();
    doc.set_clock(2026, 7, 3, 9, 5, 0);
    assert!(doc.html("auto", true).is_ok());
}

#[test]
fn the_markdown_preview_escapes_raw_html_and_keeps_only_safe_links() {
    let html = markdown_preview(
        "# T\n\n<script>alert(1)</script>\n\n[a](https://e.org) [b](javascript:x) ![p](pictures/x.png)",
    );
    assert!(html.contains("<h1>T</h1>"), "{html}");
    assert!(!html.contains("<script"), "{html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(html.contains("<a href=\"https://e.org\" rel=\"noopener noreferrer\">a</a>"));
    assert!(!html.contains("javascript") && !html.contains("<img"), "{html}");
}

fn corpus_file(path: &str) -> Option<Vec<u8>> {
    let root =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files");
    std::fs::read(root.join(path)).ok()
}

#[test]
fn a_corpus_spreadsheet_and_drawing_give_tables_and_pictures() {
    let Some(sheet) = corpus_file("infinite-mac/ClarisWorks Stationery__Balance Sheet") else {
        eprintln!("skipped: no corpus (run make corpus)");
        return;
    };
    let doc = OpenedDocument::open(&sheet, "Balance Sheet").unwrap();
    let tables = doc.tables("auto").unwrap();
    assert_ne!(tables.len(), 0);
    // Word and Excel (ADR 0078), without a clock: reproducible bytes.
    assert!(doc.xlsx("auto").unwrap().starts_with(b"PK"));
    assert_eq!(doc.docx("auto").unwrap(), doc.docx("auto").unwrap());
    assert!(
        tables[0].name().starts_with("Balance Sheet-sheet"),
        "{}",
        tables[0].name()
    );
    assert_eq!(tables[0].mime(), "text/csv;charset=utf-8");
    let painting = corpus_file("teacurran/blank_painting_6.2.9_osx.cwk").unwrap();
    let doc = OpenedDocument::open(&painting, "blank_painting_6.2.9_osx.cwk").unwrap();
    let pictures = doc.pictures();
    assert_ne!(pictures.len(), 0);
    for picture in &pictures {
        let png = picture.mime() == "image/png";
        assert!(
            !png || picture.bytes().starts_with(b"\x89PNG"),
            "{}",
            picture.name()
        );
    }
}
