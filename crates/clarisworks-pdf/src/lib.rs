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
//! let pdf = clarisworks_pdf::render_pdf(&doc, clarisworks::Encoding::MacRoman).unwrap();
//! std::fs::write("letter.pdf", pdf).unwrap();
//! ```

pub mod build;
mod error;
pub mod fonts;
mod html_writer;
pub mod inline_object;
pub mod layout;
pub mod markdown_writer;
pub mod model;
mod pdf_writer;
pub mod pict;
pub mod style;

pub use error::RenderError;
pub use html_writer::{
    write_html, write_html_titled, write_html_with, HtmlImages, HTML_CONTENT_SECURITY_POLICY,
};
pub use model::{RenderItem, RenderPage};

use clarisworks::{Document, Encoding};
use fonts::FontSet;

/// Lays `doc` out on pages, measuring with the bundled fonts.
///
/// # Errors
///
/// [`RenderError::Fonts`] only if a bundled font fails to parse (tested, so never in a
/// release build).
pub fn build_pages(doc: &Document, encoding: Encoding) -> Result<Vec<RenderPage>, RenderError> {
    let fonts = FontSet::bundled().ok_or(RenderError::Fonts)?;
    Ok(build::build_pages_with(doc, encoding, &fonts))
}

/// Writes laid-out pages as PDF.
///
/// # Errors
///
/// [`RenderError::Fonts`] for a damaged bundled font, [`RenderError::Pdf`] when the PDF
/// library rejects the content.
pub fn write_pdf(pages: &[RenderPage]) -> Result<Vec<u8>, RenderError> {
    let fonts = FontSet::bundled().ok_or(RenderError::Fonts)?;
    pdf_writer::write_pdf(pages, &fonts)
}

/// Lays out and writes `doc` as PDF in one call.
///
/// # Errors
///
/// As [`build_pages`] and [`write_pdf`].
pub fn render_pdf(doc: &Document, encoding: Encoding) -> Result<Vec<u8>, RenderError> {
    write_pdf(&build_pages(doc, encoding)?)
}

/// Lays out `doc` and writes it as one self-contained HTML document (see [`write_html`]):
/// the same pages as [`render_pdf`], with real, selectable text and full-resolution pictures.
///
/// # Errors
///
/// As [`build_pages`].
pub fn render_html(doc: &Document, encoding: Encoding) -> Result<String, RenderError> {
    render_html_with(doc, encoding, HtmlImages::Original)
}

/// As [`render_html`], with pictures encoded as `images` says ([`HtmlImages::FitToFrame`]
/// for screen display only).
///
/// # Errors
///
/// As [`build_pages`].
pub fn render_html_with(
    doc: &Document,
    encoding: Encoding,
    images: HtmlImages,
) -> Result<String, RenderError> {
    let pages = build_pages(doc, encoding)?;
    Ok(write_html_with(&pages, "ClarisWorks document", images))
}
