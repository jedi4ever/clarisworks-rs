//! Renders parsed ClarisWorks documents to PDF, in pure Rust (ADR 0016).
//!
//! Two stages with a model in between, so every source of layout data plugs in on its own:
//!
//! 1. [`build_pages`]: [`clarisworks::Document`] to [`RenderPage`]s of absolutely placed
//!    items (text already broken into lines, pictures decoded). The data the parser does not
//!    provide yet enters through the functions in [`build::hooks`].
//! 2. [`write_pdf`]: pages to PDF bytes (krilla; bundled Liberation fonts, subset), or
//!    [`write_html`]: the same pages as one self-contained HTML document (ADR 0018).
//!
//! ```no_run
//! let bytes = std::fs::read("letter.cwk").unwrap();
//! let doc = clarisworks::parse(&bytes).unwrap();
//! let pdf = clarisworks_render::render_pdf(&doc, clarisworks::Encoding::MacRoman).unwrap();
//! std::fs::write("letter.pdf", pdf).unwrap();
//! ```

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
mod render_options;
pub mod run_field;
mod shape_paint;
pub mod style;

pub use build::field_clock::ConversionTime;
pub use error::RenderError;
pub use html_writer::{
    write_html, write_html_titled, write_html_with, write_html_with_info, HtmlImages,
    HTML_CONTENT_SECURITY_POLICY,
};
pub use model::{RenderItem, RenderPage};
pub use render_options::RenderOptions;

use clarisworks::{Document, Encoding};
use fonts::FontSet;
use metadata::DocumentInfo;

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
