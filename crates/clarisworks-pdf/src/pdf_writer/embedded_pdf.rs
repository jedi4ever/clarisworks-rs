//! Pictures that are PDF documents (QuickTime `'PDF '`), drawn as their first page: a form
//! `XObject` krilla copies over with `hayro-write` (ADR 0030).
//!
//! krilla checks an embedded document only when the whole output is finished, and one bad
//! picture (a newer PDF version, a page it cannot extract) would then fail the whole
//! conversion. Each document is therefore first embedded into a throw-away one-page
//! document; only one that finishes cleanly is drawn, others get the stand-in pixels.

use krilla::geom::{Size, Transform};
use krilla::page::PageSettings;
use krilla::pdf::{Pdf, PdfDocument};
use krilla::surface::Surface;
use std::sync::Arc;

/// The document's first page, when it embeds cleanly.
#[must_use]
pub fn embeddable(data: &[u8]) -> Option<PdfDocument> {
    let pdf = Pdf::new(data.to_vec()).ok()?;
    let document = PdfDocument::new(Arc::new(pdf));
    let mut trial = krilla::Document::new();
    let mut page = trial.start_page_with(PageSettings::from_wh(10.0, 10.0)?);
    let mut surface = page.surface();
    surface.draw_pdf_page(&document, Size::from_wh(10.0, 10.0)?, 0);
    surface.finish();
    page.finish();
    trial.finish().is_ok().then_some(document)
}

/// Draws page 1 of `document` scaled into the `size` box at (`x`, `y`).
pub fn draw_pdf_picture(surface: &mut Surface, document: &PdfDocument, x: f32, y: f32, size: Size) {
    surface.push_transform(&Transform::from_translate(x, y));
    surface.draw_pdf_page(document, size, 0);
    surface.pop();
}
