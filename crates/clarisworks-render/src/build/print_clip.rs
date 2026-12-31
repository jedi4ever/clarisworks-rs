//! What part of a printed page shows. A drawing's grid cell and a slide show only their
//! content area (ADR 0045). AppleWorks clips each word-processing page to the printer's
//! imageable area from the print record (the first `rC` after `%%EndPageSetup` in its
//! PostScript, the record's page rectangle in every public word-processing print). That only
//! cuts something when the stored margins reach outside it: public teacurran `alice_N%` and
//! `alice_landscape` store zero margins, lay their text out from the paper's edge and print
//! the first 18 to 20 points of every line cut off (ADR 0070).

use crate::model::Rect;
use clarisworks::{Document, DocumentKind};

use super::page_setup::imageable_area;

/// The rectangle a page is cut to: `content` for a drawing printed on its grid (`grid`) or a
/// slide, [`print_clip`] for word processing, else `None`.
#[must_use]
pub fn page_clip(doc: &Document, content: Rect, grid: bool) -> Option<Rect> {
    if grid || doc.presentation.is_some() {
        return Some(content);
    }
    print_clip(doc)
}

/// The rectangle a word-processing page is cut to: the imageable area, when the stored
/// margins reach outside it; `None` otherwise (and for other kinds, which clip their own way).
#[must_use]
pub fn print_clip(doc: &Document) -> Option<Rect> {
    if doc.header.kind != DocumentKind::WordProcessing {
        return None;
    }
    let setup = doc.page.as_ref()?;
    let area = imageable_area(setup)?;
    let m = setup.margins;
    let outside = m.left < area.x
        || m.top < area.y
        || setup.width_pt - m.right > area.x + area.width
        || setup.height_pt - m.bottom > area.y + area.height;
    outside.then_some(area)
}
