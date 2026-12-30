//! Where a drawing's header and footer go: the frames AppleWorks stores for them on the
//! master page (zone-type 4 objects showing the header and footer zones), inside the text
//! area. Public `Function Lesson`: the footer frame spans 634–648 points below the top
//! margin and AppleWorks prints its line at 711 points from the paper's top (72 + 634 + its
//! ascent), not in the bottom margin (ADR 0041).

use super::shapes::bounds_rect;
use crate::model::Rect;
use clarisworks::{Document, DocumentKind, FramePosition, ObjectKind};

/// The stored rectangles of a drawing's header and footer frames (first page), if any.
#[must_use]
pub fn drawing_running_rects(doc: &Document) -> (Option<Rect>, Option<Rect>) {
    if doc.header.kind != DocumentKind::Drawing {
        return (None, None);
    }
    let pages = doc.layout();
    let Some(page) = pages.first() else {
        return (None, None);
    };
    let rect_of = |position: FramePosition| {
        page.objects.iter().find_map(|placed| match placed.object.kind {
            ObjectKind::TextFrame { zone_id, .. }
                if doc
                    .text_frames
                    .iter()
                    .any(|f| f.zone_id == zone_id && f.position == position) =>
            {
                Some(bounds_rect(placed))
            }
            _ => None,
        })
    };
    (rect_of(FramePosition::Header), rect_of(FramePosition::Footer))
}
