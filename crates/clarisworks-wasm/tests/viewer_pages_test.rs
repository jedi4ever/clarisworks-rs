//! The page grid's and info pane's calls (ADR 0060), natively: page count, one page as a
//! screen SVG, the document facts.
#![cfg(feature = "pdf")]

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks_wasm::viewer::OpenedDocument;
use support::layout::text_zone;
use support::pict::{embedded, pict_v2};
use support::styles::{document_start, PageSpec};
use support::{document, text_frame, TextFrameSpec};

/// A word-processing document long enough for several pages.
fn long_letter() -> Vec<u8> {
    let mut text = "Paragraph of a long synthetic letter with enough words to fill pages.\r".repeat(160);
    text.push('\0');
    let frame = text_frame(&TextFrameSpec::main(6, vec![text.as_bytes()]));
    document(6, &[frame])
}

fn sample() -> Vec<u8> {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo"));
    std::fs::read(root.join("../clarisworks/tests/fixtures/sample.cwk")).expect("sample fixture")
}

#[test]
fn page_count_and_page_svgs_are_the_pages_svg_draws() {
    let doc = OpenedDocument::open(&long_letter(), "long.cwk").unwrap();
    let count = doc.page_count("auto").unwrap();
    assert!(count > 1, "{count} page(s)");
    let all = doc.svg("auto").unwrap();
    assert_eq!(all.len(), count);
    for page in 1..=count {
        let one = doc.page_svg("auto", page).unwrap();
        assert!(one.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        // No pictures here, so the screen SVG is the `cwk svg` page byte for byte.
        assert_eq!(one, all[page - 1], "page {page}");
    }
    assert!(doc.page_svg("auto", 0).is_err());
    assert!(doc.page_svg("auto", count + 1).is_err());
    assert!(doc.page_svg("ebcdic", 1).is_err());
    assert!(doc.page_count("ebcdic").is_err());
}

#[test]
fn the_screen_html_is_the_converters_and_numbers_its_pages() {
    let doc = OpenedDocument::open(&long_letter(), "long.cwk").unwrap();
    let count = doc.page_count("auto").unwrap();
    let html = doc.html("auto", true).unwrap();
    assert_eq!(html.matches("<section class=\"page\"").count(), count);
    assert!(html.contains(&format!("id=\"page-{count}\"")));
    // Written from the kept layout, it is what the converter writes in one call.
    for bytes in [long_letter(), sample()] {
        let doc = OpenedDocument::open(&bytes, "x.cwk").unwrap();
        doc.page_count("auto").unwrap();
        let parsed = clarisworks::parse(&bytes).unwrap();
        let converter = clarisworks_render::Converter::new(&parsed);
        let direct = converter
            .html_images(clarisworks_render::HtmlImages::FitToFrame)
            .html();
        assert_eq!(doc.html("auto", true).unwrap(), direct.unwrap());
    }
    // A new clock drops the kept layout (date fields would show the old moment).
    let mut again = OpenedDocument::open(&long_letter(), "long.cwk").unwrap();
    again.page_count("auto").unwrap();
    again.set_clock(2026, 12, 30, 12, 0, 0);
    assert_eq!(
        again.html("auto", true).unwrap(),
        again.html("auto", true).unwrap()
    );
}

#[test]
fn document_info_counts_pages_words_and_fonts() {
    let doc = OpenedDocument::open(&long_letter(), "long.cwk").unwrap();
    let info: serde_json::Value = serde_json::from_str(&doc.document_info("auto").unwrap()).unwrap();
    assert_eq!(info["pages"], doc.page_count("auto").unwrap());
    assert_eq!(info["words"], 160 * 12);
    assert_eq!(info["characters"], 160 * 69);
    assert_eq!(info["charts"], 0);
    assert_eq!(info["movies"], 0);
    assert!(info["slides"].is_null());
    assert_eq!(info["version"], "AppleWorks 6");
    assert!(info["fonts"].is_array());
    assert!(doc.document_info("ebcdic").is_err());
    let sample = OpenedDocument::open(&sample(), "sample.cwk").unwrap();
    let facts: serde_json::Value = serde_json::from_str(&sample.document_info("auto").unwrap()).unwrap();
    assert_eq!(facts["pages"], 1);
    assert!(facts["words"].as_u64().unwrap() > 3, "{facts}");
}

#[test]
fn a_presentation_has_one_page_per_slide() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo"));
    let bytes =
        std::fs::read(root.join("../clarisworks/tests/fixtures/presentations/pres-two-slides.cwk")).unwrap();
    let doc = OpenedDocument::open(&bytes, "slides.cwk").unwrap();
    let info: serde_json::Value = serde_json::from_str(&doc.document_info("auto").unwrap()).unwrap();
    assert_eq!(info["slides"], 2);
    assert_eq!(doc.page_count("auto").unwrap(), 2);
}

#[test]
fn a_picture_the_pdf_cannot_draw_is_named_in_the_warnings_and_its_note() {
    // A PICT with nothing but a comment: kept as a file, drawn as an empty frame.
    let mut file = long_letter();
    file.extend_from_slice(&embedded(&pict_v2(24, 12)));
    let doc = OpenedDocument::open(&file, "pic.cwk").unwrap();
    let pictures = doc.pictures();
    assert_eq!(pictures.len(), 1);
    assert_eq!(
        (pictures[0].name(), pictures[0].mime()),
        ("pic-picture-1.pct", "image/x-pict")
    );
    assert!(
        pictures[0].note().starts_with("24x12, PICT v2 at 0x"),
        "{}",
        pictures[0].note()
    );
    let warnings = doc.pdf_warnings("auto").unwrap();
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].starts_with("picture 1 (offset "), "{warnings:?}");
    assert!(doc.pdf_warnings("ebcdic").is_err());
    let plain = OpenedDocument::open(&long_letter(), "long.cwk").unwrap();
    assert_eq!(plain.pdf_warnings("auto").unwrap(), Vec::<String>::new());
}

#[test]
fn a_page_with_a_page_setup_draws_as_cwk_svg_draws_it() {
    // Page setup present (Letter, no Reduce or Enlarge): the thumbnail is the `cwk svg` page.
    let mut file = document_start(&PageSpec::letter(5));
    file.extend_from_slice(&text_zone(5, 1, 0, b"Set up"));
    let doc = OpenedDocument::open(&file, "setup.cwk").unwrap();
    assert!(clarisworks::parse(&file).unwrap().page.is_some());
    assert_eq!(doc.page_svg("auto", 1).unwrap(), doc.svg("auto").unwrap()[0]);
}

#[test]
fn the_largest_file_is_the_default_limit() {
    assert_eq!(
        OpenedDocument::max_file_bytes(),
        clarisworks::Limits::default().max_file_bytes
    );
    assert_eq!(OpenedDocument::max_file_bytes(), 512 << 20);
}
