//! The page objects text wraps around (`GraphicStyle.wrap` Regular or Irregular; both by
//! the bounding box, ADR 0023), for the body flow and for text boxes, as keep-out boxes: the
//! object's bounds grown by its pen and, sideways, its wrap gutter (ADR 0061).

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
                .map(move |placed| (index, keep_out(placed)))
        })
        .collect()
}

/// The wrap objects among `in_front` (the objects drawn after a text box on its page).
#[must_use]
pub fn obstacles_in_front(doc: &Document, in_front: &[PlacedObject]) -> Vec<Rect> {
    in_front
        .iter()
        .filter(|placed| wraps_text(doc, placed))
        .map(keep_out)
        .collect()
}

/// AppleWorks's wrap gutter for objects that store none (before ClarisWorks 5).
const DEFAULT_GUTTER: f32 = 5.0;

/// The box text keeps out of: the object's bounds grown by its pen width, and left and right
/// by its gutter too (public "Press Release": a spreadsheet frame at x 125-441 with a 2-point
/// pen and a 5-point gutter; AppleWorks starts the text right of it at 448 and stops it left
/// of it before 118; public "Business Card 1": lines 3 points below a label box are not
/// pushed aside, so the gutter does not count above and below).
fn keep_out(placed: &PlacedObject) -> Rect {
    let style = &placed.object.style;
    let pen = if style.has_line() { style.line_width } else { 0.0 };
    let gutter = style.wrap_gutter.map_or(DEFAULT_GUTTER, f32::from) + pen;
    let bounds = bounds_rect(placed);
    Rect {
        x: bounds.x - gutter,
        y: bounds.y - pen,
        width: bounds.width + 2.0 * gutter,
        height: bounds.height + 2.0 * pen,
    }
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
