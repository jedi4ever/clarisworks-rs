//! The header and footer of a flowing document. The `DocInfo` names the document's own
//! (`hooks::header_footer_frames`); many public files name none there and give the body's
//! sections their zones instead, which our PDF prints per page (`running_by_page`). Word
//! gets one header and one footer: the document's own, else the frame most pages of our
//! layout print, and a bare first page when the first section has a title page. A body
//! flowed from the saved page layout puts them where our PDF prints them (`place_running`).

use crate::docx::model::PageSpec;
use clarisworks::{Document, TextFrame};
use clarisworks_render::internals::build::{hooks, running_by_page, running_rect, PageGeometry, Running};

/// The header, the footer and whether the first page goes without them.
#[derive(Debug, Clone, Copy)]
pub struct RunningFrames<'a> {
    /// The header frame.
    pub header: Option<&'a TextFrame>,
    /// The footer frame.
    pub footer: Option<&'a TextFrame>,
    /// The first page shows neither (Word's `w:titlePg`).
    pub title_page: bool,
}

/// The running frames of `doc` laid out on `pages` pages.
#[must_use]
pub fn running_frames(doc: &Document, pages: usize) -> RunningFrames<'_> {
    let default = hooks::header_footer_frames(doc);
    let by_page = running_by_page(doc, default, pages.max(1));
    let header = default.0.or_else(|| most_printed(&by_page, |page| page.0));
    let footer = default.1.or_else(|| most_printed(&by_page, |page| page.1));
    let bare_first = by_page
        .first()
        .is_some_and(|page| page.0.is_none() && page.1.is_none());
    let later = by_page
        .iter()
        .skip(1)
        .any(|page| page.0.is_some() || page.1.is_some());
    RunningFrames {
        header,
        footer,
        title_page: bare_first && later,
    }
}

/// Word's header and footer distances from the paper's edges where our PDF prints the frames
/// (`running_rect`): a frame with a stored box inside the text area, the header from its
/// top and the footer ending at its bottom; frames without one keep `page`'s distances.
pub fn place_running(doc: &Document, frames: &RunningFrames, geometry: &PageGeometry, page: &mut PageSpec) {
    let (header_box, footer_box) = hooks::header_footer_rects(doc, geometry);
    let content = geometry.content;
    if let Some(frame) = frames.header {
        let rect = running_rect(doc, frame, true, content, header_box);
        if rect != header_box {
            page.header = rect.y.max(0.0);
        }
    }
    if let Some(frame) = frames.footer {
        let rect = running_rect(doc, frame, false, content, footer_box);
        if rect != footer_box {
            page.footer = (geometry.paper.height - rect.bottom()).max(0.0);
        }
    }
}

/// The frame (by zone) that most pages print in the slot `pick` reads.
fn most_printed<'a>(
    pages: &[Running<'a>],
    pick: impl Fn(&Running<'a>) -> Option<&'a TextFrame>,
) -> Option<&'a TextFrame> {
    let mut counts: Vec<(&TextFrame, usize)> = Vec::new();
    for frame in pages.iter().filter_map(&pick) {
        match counts.iter_mut().find(|(seen, _)| seen.zone_id == frame.zone_id) {
            Some((_, count)) => *count += 1,
            None => counts.push((frame, 1)),
        }
    }
    counts
        .into_iter()
        .rev()
        .max_by_key(|(_, count)| *count)
        .map(|(frame, _)| frame)
}

#[cfg(test)]
#[path = "running_test.rs"]
mod tests;
