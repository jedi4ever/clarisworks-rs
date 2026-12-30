//! The high-level conversions (ADR 0038), as an outside user writes them: one call per
//! format on the opened document, a small builder when options are needed.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks_render::prelude::*;
use clarisworks_render::{
    has_decoder, render_html_with, render_markdown, render_pdf_with, render_svg, ConversionTime, HtmlImages,
    MarkdownOptions, MediaMode, RenderOptions,
};
use support::pict::{embedded, pict_v2, preview};
use support::quicktime::{qtim_record, quicktime_pict, tiny_jpeg};

fn hello() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("../clarisworks/tests/fixtures/hello.cwk")
}

const NOW: ConversionTime = ConversionTime {
    year: 2026,
    month: 7,
    day: 3,
    hour: 9,
    minute: 5,
    second: 0,
};

#[test]
fn every_format_is_one_call_on_the_opened_document() {
    let doc = open(hello()).unwrap();
    let encoding = doc.encoding();
    assert_eq!(
        doc.to_pdf().unwrap(),
        clarisworks_render::render_pdf(&doc, encoding).unwrap()
    );
    assert_eq!(
        doc.to_html().unwrap(),
        clarisworks_render::render_html(&doc, encoding).unwrap()
    );
    assert_eq!(doc.to_markdown(), render_markdown(&doc, encoding));
    assert_eq!(doc.to_svg(), render_svg(&doc, encoding));
    assert_eq!(doc.page_count().unwrap(), 1);
}

#[test]
fn the_converter_takes_encoding_clock_and_html_image_mode() {
    let doc = open(hello()).unwrap();
    let converter = doc.convert().encoding(Encoding::Windows1252).now(NOW);
    let options = RenderOptions::default().now(NOW);
    assert_eq!(
        converter.pdf().unwrap(),
        render_pdf_with(&doc, Encoding::Windows1252, &options).unwrap()
    );
    let screen = converter
        .clone()
        .html_images(HtmlImages::FitToFrame)
        .html()
        .unwrap();
    let expected = render_html_with(
        &doc,
        Encoding::Windows1252,
        &options.images(HtmlImages::FitToFrame),
    );
    assert_eq!(screen, expected.unwrap());
    assert_eq!(
        Converter::new(&doc)
            .encoding(Encoding::MacRoman)
            .pages()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(converter.warnings().len(), 0);
}

#[test]
fn the_converter_takes_markdown_options() {
    let doc = open(hello()).unwrap();
    let options = MarkdownOptions::default().headers(true).media(MediaMode::Embed);
    let markdown = doc.convert().markdown_options(options).markdown_document();
    assert!(markdown.text.starts_with("Hello from ClarisWorks."));
    assert_eq!(markdown.warnings.len(), 0);
    assert_eq!(doc.convert().markdown(), doc.to_markdown());
}

#[test]
fn picture_files_have_names_extensions_and_mime_types() {
    let jpeg = tiny_jpeg(6, 4, 400);
    let mut bytes = support::header(6, 0, 600);
    for part in [
        embedded(&quicktime_pict(6, 4, b"jpeg", &jpeg, false)),
        qtim_record(b"JPG ", &jpeg),
        preview(&pict_v2(8, 8)),
    ] {
        bytes.extend_from_slice(&part);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
    }
    let doc = open_bytes(&bytes).unwrap();
    let files = doc.picture_files("report");
    let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "report-picture-1.png",
            "report-picture-2.jpg",
            "report-preview.pct"
        ]
    );
    assert_eq!((files[0].mime, files[0].extension()), ("image/png", "png"));
    assert!(files[0].bytes.starts_with(b"\x89PNG"));
    assert_eq!(
        (files[1].mime, files[1].bytes.as_slice()),
        ("image/jpeg", jpeg.as_slice())
    );
    assert_eq!(
        files[2].bytes.len(),
        512 + doc.pictures[2].data.len(),
        "PICT file header"
    );
    assert!(files[2].note.ends_with("could not decode"), "{}", files[2].note);
    assert!(has_decoder(&doc.pictures[0]) && has_decoder(&doc.pictures[1]));
    assert_eq!(open(hello()).unwrap().picture_files("hello").len(), 0);
}

#[test]
fn the_converter_takes_all_render_options_at_once_and_gives_the_plain_text() {
    let doc = open(hello()).unwrap();
    let options = RenderOptions::default().now(NOW).images(HtmlImages::FitToFrame);
    let converter = doc.convert().render_options(options);
    assert_eq!(
        converter.html().unwrap(),
        render_html_with(&doc, doc.encoding(), &options).unwrap()
    );
    assert_eq!(converter.text(), doc.plain_text(doc.encoding()));
    assert!(converter.text().starts_with("Hello from ClarisWorks."));
}

#[test]
fn render_errors_say_which_stage_failed() {
    use clarisworks_render::RenderError;
    assert_eq!(RenderError::Fonts.to_string(), "a bundled font could not be read");
    assert_eq!(
        RenderError::Pdf("bad page".into()).to_string(),
        "PDF writer: bad page"
    );
    assert_eq!(
        RenderError::UndecodablePicture.to_string(),
        "the picture could not be decoded"
    );
    assert_eq!(RenderError::Png("short".into()).to_string(), "PNG encoder: short");
}

#[test]
fn print_scales_are_equal_bit_for_bit() {
    use clarisworks_render::PrintScale;
    assert_eq!(PrintScale(0.5), PrintScale(0.5));
    assert_ne!(PrintScale(0.5), PrintScale(0.75));
    assert_ne!(
        PrintScale(0.0),
        PrintScale(-0.0),
        "unlike f32, -0 is another scale"
    );
}
