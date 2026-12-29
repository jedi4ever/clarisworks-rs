//! The page objects text wraps around (`GraphicStyle.wrap` Regular or Irregular; both by
//! the bounding box, ADR 0023), for the body flow and for text boxes.

use super::shapes::bounds_rect;
use crate::model::Rect;
use clarisworks::{Document, FramePosition, ObjectKind, PlacedObject, Wrap};

/// Every wrap object the layout places, with its 0-based page, that the body text flows
/// around: all of them but the body's own frames and header or footer frames.
#[must_use]
pub fn body_obstacles(doc: &Document) -> Vec<(usize, Rect)> {
    doc.layout()
        .iter()
        .flat_map(|page| {
            let index = usize::from(page.number.saturating_sub(1));
            page.objects
                .iter()
                .filter(|placed| wraps_text(doc, placed))
                .map(move |placed| (index, bounds_rect(placed)))
        })
        .collect()
}

/// The wrap objects among `in_front` (the objects drawn after a text box on its page).
#[must_use]
pub fn obstacles_in_front(doc: &Document, in_front: &[PlacedObject]) -> Vec<Rect> {
    in_front
        .iter()
        .filter(|placed| wraps_text(doc, placed))
        .map(bounds_rect)
        .collect()
}

/// Whether text flows around `placed`: wrap is set and it is not a frame of the body,
/// a header or a footer.
fn wraps_text(doc: &Document, placed: &PlacedObject) -> bool {
    if !matches!(placed.object.style.wrap, Wrap::Regular | Wrap::Irregular) {
        return false;
    }
    match placed.object.kind {
        ObjectKind::TextFrame { zone_id, .. } => !doc.text_frames.iter().any(|frame| {
            frame.zone_id == zone_id
                && matches!(
                    frame.position,
                    FramePosition::Main | FramePosition::Header | FramePosition::Footer
                )
        }),
        _ => true,
    }
}
