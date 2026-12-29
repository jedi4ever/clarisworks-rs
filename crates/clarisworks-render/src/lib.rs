//! Lays parsed ClarisWorks documents out on pages and writes them as PDF, HTML, SVG or
//! Markdown, in pure Rust (ADRs 0016, 0018, 0026). Developer guide: `docs/library.md`.
//!
//! One call per format, all at the crate root (ADR 0037): [`render_pdf`] (bytes),
//! [`render_html`] (one self-contained page), [`render_markdown`] (reading order, not page
//! layout) and [`render_svg`] (one SVG per page of the drawing layout). The `_with` forms take
//! options: [`RenderOptions`] for PDF and HTML (the moment date and time fields show,
//! [`ConversionTime`], `None` leaving them empty so output is reproducible; how HTML encodes
//! pictures, [`HtmlImages::Original`] at full resolution unless the page is only for a
//! screen), [`MarkdownOptions`] for Markdown. Pictures: [`decode_picture`] gives RGBA pixels,
//! [`picture_png`] / [`encode_png`] / [`bitmap_png`] PNG files.
//!
//! ```
//! use clarisworks::{parse_with, Limits};
//! use clarisworks_render::{render_html_with, render_markdown, render_pdf_with, render_svg};
//! use clarisworks_render::{ConversionTime, RenderOptions};
//!
//! let bytes = include_bytes!("../../clarisworks/tests/fixtures/hello.cwk");
//! let doc = parse_with(bytes, &Limits::default())?;
//! let now = ConversionTime { year: 2026, month: 7, day: 3, hour: 9, minute: 5, second: 0 };
//! let options = RenderOptions { now: Some(now), ..RenderOptions::default() };
//! let encoding = doc.detect_encoding();
//!
//! let pdf = render_pdf_with(&doc, encoding, &options)?;
//! assert!(pdf.starts_with(b"%PDF-"));
//! let html = render_html_with(&doc, encoding, &options)?;
//! assert!(html.contains("Hello from ClarisWorks."));
//! assert!(render_markdown(&doc, encoding).starts_with("Hello from ClarisWorks."));
//! assert_eq!(render_svg(&doc, encoding).len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Underneath are two stages with a model in between: [`build_pages`] turns a
//! [`clarisworks::Document`] into [`RenderPage`]s of absolutely placed items (text broken
//! into lines, pictures decoded; data the parser does not provide yet enters through
//! [`build::hooks`]), and [`write_pdf`] / [`write_html`] draw those pages.

#![warn(missing_docs)]

mod alignment;
pub mod build;
mod colour_font;
mod error;
pub mod fonts;
mod html_writer;
pub mod inline_object;
pub mod layout;
pub mod links;
pub mod markdown_writer;
pub mod metadata;
pub mod model;
mod page_breaks;
mod pdf_writer;
pub mod pict;
mod png_export;
mod render_options;
pub mod run_field;
mod shape_model;
mod shape_paint;
pub mod style;
mod svg_writer;

pub use build::field_clock::ConversionTime;
pub use error::RenderError;
pub use html_writer::{
    write_html, write_html_titled, write_html_with, write_html_with_info, HtmlImages,
    HTML_CONTENT_SECURITY_POLICY,
};
pub use markdown_writer::{
    render_markdown, render_markdown_with, FrontMatter, MarkdownDocument, MarkdownOptions, MediaLinks,
    MediaMode,
};
pub use metadata::DocumentInfo;
pub use model::{RenderItem, RenderPage, RgbaImage};
pub use pict::decode_picture;
pub use png_export::{bitmap_png, encode_png, picture_png};
pub use render_options::RenderOptions;
pub use svg_writer::render_svg;

/// The examples of `docs/library.md`, compiled by `cargo test --doc` (ADR 0036).
#[cfg(doctest)]
#[doc = include_str!("../../../docs/library.md")]
pub struct LibraryGuideExamples;

use clarisworks::{Document, Encoding};
use fonts::FontSet;

/// Lays `doc` out on pages, measuring with the bundled fonts.
///
/// # Errors
///
/// [`RenderError::Fonts`] only if a bundled font fails to parse (tested, so never in a
/// release build).
pub fn build_pages(doc: &Document, encoding: Encoding) -> Result<Vec<RenderPage>, RenderError> {
    build_pages_with_options(doc, encoding, &RenderOptions::default())
}

/// Like [`build_pages`], with `options` (the moment date and time fields show).
///
/// # Errors
///
/// As [`build_pages`].
pub fn build_pages_with_options(
    doc: &Document,
    encoding: Encoding,
    options: &RenderOptions,
) -> Result<Vec<RenderPage>, RenderError> {
    let fonts = FontSet::bundled().ok_or(RenderError::Fonts)?;
    Ok(build::field_clock::with_clock(options.now, || {
        build::build_pages_with(doc, encoding, &fonts)
    }))
}

/// Writes laid-out pages as PDF.
///
/// # Errors
///
/// [`RenderError::Fonts`] for a damaged bundled font, [`RenderError::Pdf`] when the PDF
/// library rejects the content.
pub fn write_pdf(pages: &[RenderPage]) -> Result<Vec<u8>, RenderError> {
    write_pdf_with_info(pages, &DocumentInfo::default())
}

/// Writes laid-out pages as PDF with `info` (title, author, …) as its metadata.
///
/// # Errors
///
/// As [`write_pdf`].
pub fn write_pdf_with_info(pages: &[RenderPage], info: &DocumentInfo) -> Result<Vec<u8>, RenderError> {
    let fonts = FontSet::bundled().ok_or(RenderError::Fonts)?;
    pdf_writer::write_pdf(pages, &fonts, info)
}

/// Lays out and writes `doc` as PDF in one call, its summary as the PDF metadata.
///
/// # Errors
///
/// As [`build_pages`] and [`write_pdf`].
pub fn render_pdf(doc: &Document, encoding: Encoding) -> Result<Vec<u8>, RenderError> {
    render_pdf_with(doc, encoding, &RenderOptions::default())
}

/// [`render_pdf`] with `options`.
///
/// # Errors
///
/// As [`render_pdf`].
pub fn render_pdf_with(
    doc: &Document,
    encoding: Encoding,
    options: &RenderOptions,
) -> Result<Vec<u8>, RenderError> {
    let pages = build_pages_with_options(doc, encoding, options)?;
    write_pdf_with_info(&pages, &DocumentInfo::for_pdf(doc, encoding))
}

/// Lays out `doc` and writes it as one self-contained HTML document (see [`write_html`]):
/// the same pages as [`render_pdf`], with real, selectable text and full-resolution pictures.
///
/// # Errors
///
/// As [`build_pages`].
pub fn render_html(doc: &Document, encoding: Encoding) -> Result<String, RenderError> {
    render_html_with(doc, encoding, &RenderOptions::default())
}

/// [`render_html`] with `options`: the moment date and time fields show, and how pictures
/// are encoded ([`HtmlImages::FitToFrame`] for screen display only).
///
/// # Errors
///
/// As [`render_html`].
pub fn render_html_with(
    doc: &Document,
    encoding: Encoding,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    let pages = build_pages_with_options(doc, encoding, options)?;
    let info = DocumentInfo::from_document(doc, encoding);
    Ok(write_html_with_info(
        &pages,
        "ClarisWorks document",
        &info,
        options.images,
    ))
}
