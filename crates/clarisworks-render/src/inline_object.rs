//! Objects anchored to a character of the text (AppleWorks inline graphics): a picture or a
//! group that sits in a line like a big glyph, bottom on the baseline.
//!
//! Layout treats an [`InlineObject`] run as one unbreakable box of its width whose ascent
//! is its height; [`lift_inline_objects`] then turns every placed box into page items (text
//! boxes inside are laid out then), so the
//! writers only ever see plain items.

use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem, RenderPage, ShapeGeometry, TextBlock};
use crate::style::Paragraph;
use std::sync::Arc;

/// The text a run holding an inline object carries (one character, never drawn).
pub const OBJECT_CHARACTER: char = '\u{fffc}';

/// What an inline graphic draws, in points relative to its top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineObject {
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
    /// What the graphic draws, positioned relative to its top-left corner.
    pub items: Vec<RenderItem>,
    /// Text boxes of the graphic, laid out when the object is lifted onto the page.
    pub text_boxes: Vec<InlineTextBox>,
}

/// A text box inside an inline graphic: its frame (relative, like `items`) and its text.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineTextBox {
    /// The text box's frame, relative to the graphic's top-left corner.
    pub rect: Rect,
    /// The text box's paragraphs.
    pub paragraphs: Vec<Paragraph>,
}

/// A shared inline object (paragraphs and lines are cloned during layout).
pub type InlineRef = Arc<InlineObject>;

/// Replaces every inline-object segment of the pages' text blocks (and table cells) by the
/// object's items, placed with their bottom on the segment's baseline.
pub fn lift_inline_objects(pages: &mut [RenderPage], measure: &dyn TextMeasure) {
    for page in pages {
        let mut lifted = Vec::new();
        for item in &mut page.items {
            match item {
                RenderItem::TextBlock(block) => lift_from_block(block, &mut lifted, measure),
                RenderItem::Table(table) => {
                    for cell in &mut table.cells {
                        lift_from_block(cell, &mut lifted, measure);
                    }
                }
                _ => {}
            }
        }
        page.items.extend(lifted);
    }
}

fn lift_from_block(block: &mut TextBlock, lifted: &mut Vec<RenderItem>, measure: &dyn TextMeasure) {
    for line in &mut block.lines {
        for segment in &line.segments {
            if let Some(object) = &segment.inline {
                let (dx, dy) = (segment.x, line.baseline - object.height);
                lifted.extend(object.items.iter().map(|item| translated(item, dx, dy)));
                for text_box in &object.text_boxes {
                    let rect = Rect {
                        x: text_box.rect.x + dx,
                        y: text_box.rect.y + dy,
                        ..text_box.rect
                    };
                    let mut inner = lay_out_block(rect, &text_box.paragraphs, measure);
                    lift_from_block(&mut inner, lifted, measure);
                    lifted.push(RenderItem::TextBlock(inner));
                }
            }
        }
        line.segments.retain_mut(keep_marks_of_object);
    }
}

/// Keeps an inline-object segment that carries a link or bookmark as an empty segment of
/// the object's width (so the marks still have a place, ADR 0028); drops the others.
fn keep_marks_of_object(segment: &mut crate::model::TextSegment) -> bool {
    if segment.inline.is_none() {
        return true;
    }
    if segment.style.link.is_none() && segment.style.bookmark.is_none() {
        return false;
    }
    segment.inline = None;
    segment.text.clear();
    true
}

/// `item` moved by (`dx`, `dy`) points.
#[must_use]
pub fn translated(item: &RenderItem, dx: f32, dy: f32) -> RenderItem {
    let rect = |r: Rect| Rect {
        x: r.x + dx,
        y: r.y + dy,
        ..r
    };
    let point = |(x, y): (f32, f32)| (x + dx, y + dy);
    let mut item = item.clone();
    match &mut item {
        RenderItem::TextBlock(block) => move_block(block, dx, dy),
        RenderItem::Image(image) => {
            image.rect = rect(image.rect);
            if let Some(turn) = &mut image.rotation {
                turn.centre = point(turn.centre);
            }
        }
        RenderItem::Table(table) => {
            table.rect = rect(table.rect);
            for cell in &mut table.cells {
                move_block(cell, dx, dy);
            }
            for clip in &mut table.clips {
                *clip = rect(*clip);
            }
        }
        RenderItem::Shape(shape) => {
            if let Some(turn) = &mut shape.rotation {
                turn.centre = point(turn.centre);
            }
            match &mut shape.geometry {
                ShapeGeometry::Line { from, to } => {
                    *from = point(*from);
                    *to = point(*to);
                }
                ShapeGeometry::Rectangle(r)
                | ShapeGeometry::Oval(r)
                | ShapeGeometry::RoundRect { rect: r, .. } => {
                    *r = rect(*r);
                }
                ShapeGeometry::Polyline { points, .. } => {
                    for p in points {
                        *p = point(*p);
                    }
                }
            }
        }
    }
    item
}

fn move_block(block: &mut TextBlock, dx: f32, dy: f32) {
    block.rect.x += dx;
    block.rect.y += dy;
    if let Some(turn) = &mut block.rotation {
        turn.centre = (turn.centre.0 + dx, turn.centre.1 + dy);
    }
    for line in &mut block.lines {
        line.baseline += dy;
        for segment in &mut line.segments {
            segment.x += dx;
        }
    }
}

#[cfg(test)]
#[path = "inline_object_test.rs"]
mod tests;

#[cfg(test)]
#[path = "inline_object_moves_test.rs"]
mod moves_tests;
