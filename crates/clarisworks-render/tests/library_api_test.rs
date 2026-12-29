//! The library entry points at the crate root (ADR 0037): Markdown next to PDF and HTML, one
//! SVG per page, PNG bytes for pictures and bitmaps.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::{
    markdown_writer, render_markdown, render_markdown_with, render_svg, MarkdownDocument, MarkdownOptions,
};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::layout::text_zone;
use support::styles::{document_start, PageSpec};

const RECTANGLE: u8 = 3;

fn hello() -> clarisworks::Document {
    parse(include_bytes!("../../clarisworks/tests/fixtures/hello.cwk")).unwrap()
}

#[test]
fn markdown_is_at_the_root_like_pdf_and_html() {
    let doc = hello();
    let markdown = render_markdown(&doc, Encoding::MacRoman);
    assert!(markdown.starts_with("Hello from ClarisWorks."), "{markdown}");
    let with: MarkdownDocument = render_markdown_with(&doc, Encoding::MacRoman, &MarkdownOptions::default());
    assert_eq!(with.text, markdown);
    // The module path keeps working.
    assert_eq!(
        markdown_writer::render_markdown(&doc, Encoding::MacRoman),
        markdown
    );
}

#[test]
fn render_svg_gives_one_svg_document_per_page_with_the_shapes() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    let spec = RecordSpec::new(RECTANGLE, [100.0, 10.0, 150.0, 300.0]);
    bytes.extend_from_slice(&graphics_zone(5, 2, &[record(5, &spec)]));
    let doc = parse(&bytes).unwrap();
    let pages = render_svg(&doc, Encoding::MacRoman);
    assert_eq!(pages.len(), doc.layout().len());
    let first = &pages[0];
    assert!(
        first.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "{first}"
    );
    assert!(first.ends_with("</svg>\n"), "{first}");
    assert!(first.contains("<rect x="), "{first}");
}

#[test]
fn render_svg_draws_the_hello_fixture_on_one_page() {
    let pages = render_svg(&hello(), Encoding::MacRoman);
    assert_eq!(pages.len(), 1);
    assert!(pages[0].contains("viewBox=\"0 0 612 792\""), "{}", pages[0]);
}

#[test]
fn png_helpers_and_the_picture_types_are_at_the_root() {
    let image = clarisworks_render::RgbaImage {
        width: 1,
        height: 1,
        pixels: vec![10, 20, 30, 255],
        jpeg: None,
        pdf: None,
    };
    assert!(clarisworks_render::encode_png(&image)
        .unwrap()
        .starts_with(b"\x89PNG"));
    let doc = hello();
    let decoded: Vec<_> = doc
        .pictures
        .iter()
        .filter_map(clarisworks_render::decode_picture)
        .collect();
    let encoded: Vec<_> = doc
        .pictures
        .iter()
        .filter_map(|p| clarisworks_render::picture_png(p).ok())
        .collect();
    assert_eq!(decoded.len(), encoded.len());
    let info = clarisworks_render::DocumentInfo::from_document(&doc, Encoding::MacRoman);
    assert!(clarisworks_render::write_pdf_with_info(&[], &info).is_ok());
}

#[test]
#[allow(deprecated)] // the old name must keep working
fn write_markdown_is_the_old_name_of_render_markdown_with() {
    let (doc, options) = (hello(), MarkdownOptions::default());
    let old = markdown_writer::write_markdown(&doc, Encoding::MacRoman, &options);
    assert_eq!(old, render_markdown_with(&doc, Encoding::MacRoman, &options));
}
