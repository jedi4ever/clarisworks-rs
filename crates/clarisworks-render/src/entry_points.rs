//! The low-level layer (ADR 0037): one function per format, with a `_with` form for options,
//! and the two stages underneath (lay out, then write). [`crate::Converter`] calls these.

use crate::build;
use crate::fonts::FontSet;
use crate::html_writer::write_html_with_info;
use crate::{pdf_writer, DocumentInfo, RenderError, RenderOptions, RenderPage};
use clarisworks::{Document, Encoding};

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

/// Lays out `doc` and writes it as one self-contained HTML document (see
/// [`crate::write_html`]): the same pages as [`render_pdf`], with real, selectable text and
/// full-resolution pictures.
///
/// # Errors
///
/// As [`build_pages`].
pub fn render_html(doc: &Document, encoding: Encoding) -> Result<String, RenderError> {
    render_html_with(doc, encoding, &RenderOptions::default())
}

/// [`render_html`] with `options`: the moment date and time fields show, and how pictures
/// are encoded ([`crate::HtmlImages::FitToFrame`] for screen display only).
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
