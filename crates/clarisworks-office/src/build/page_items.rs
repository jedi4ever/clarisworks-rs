//! Placed page items (the renderer's [`RenderItem`]s in page coordinates) as Word objects at
//! the same page positions, in painting order: text blocks as text boxes, pictures as
//! anchored pictures, plain shapes as Word shapes, grids of cells as floating tables; what
//! Word cannot draw (gradients, patterns, turned or mirrored items) as a picture of itself.

use super::block_text::{block_bottom, block_paragraphs};
use super::raster::{item_rect, picture_of, raster_picture};
use super::sheet_table::floating_table;
use crate::docx::model::{AnchorKind, Anchored, ShapeSpec, Table, TextBoxSpec};
use clarisworks_render::model::{Rect, RenderItem, ShapeItem};

/// A placed object: anchored to a paragraph, or a floating table.
#[derive(Debug, Clone, PartialEq)]
pub enum Placed {
    /// A picture, text box or shape.
    Object(Anchored),
    /// A table at a page position.
    Table(Table),
}

/// The Word objects for `items`, in their order (later ones on top).
#[must_use]
pub fn placed_objects(items: &[RenderItem]) -> Vec<Placed> {
    items.iter().filter_map(placed).collect()
}

fn placed(item: &RenderItem) -> Option<Placed> {
    let object = |rect: Rect, kind: AnchorKind| {
        Some(Placed::Object(Anchored {
            rect,
            behind: false,
            kind,
        }))
    };
    match item {
        RenderItem::TextBlock(block) if block.rotation.is_none() => {
            let paragraphs = block_paragraphs(block);
            if paragraphs.is_empty() {
                return None;
            }
            let rect = Rect {
                height: block_bottom(block) - block.rect.y + 1.0,
                ..block.rect
            };
            object(
                rect,
                AnchorKind::TextBox(TextBoxSpec {
                    paragraphs,
                    fill: None,
                    line: None,
                }),
            )
        }
        RenderItem::Image(image) if image.rotation.is_none() && !image.mirrored => object(
            image.rect,
            AnchorKind::Picture(picture_of(&image.image, image.rect.width, image.rect.height)?),
        ),
        RenderItem::Shape(shape) if plain(shape) => object(
            item_rect(item),
            AnchorKind::Shape(ShapeSpec {
                geometry: shape.geometry.clone(),
                fill: shape.fill,
                line: shape.stroke.map(|colour| (colour, shape.stroke_width)),
            }),
        ),
        RenderItem::Table(table) => floating_table(table).map(Placed::Table),
        other => {
            let pad = match other {
                RenderItem::Shape(shape) => shape.stroke_width.max(0.0) + 1.0,
                _ => 0.0,
            };
            let rect = turned_box(other, pad);
            object(
                rect,
                AnchorKind::Picture(raster_picture(std::slice::from_ref(other), rect)?),
            )
        }
    }
}

/// Puts the objects painted before a page's last table behind the text: Word draws floating
/// tables in the text, under every anchored object in front of it, so a fill our page paints
/// under a sheet's cells would hide them (public `Car For Sale Sign`).
pub fn behind_tables(placed: &mut [Placed]) {
    let Some(last) = placed.iter().rposition(|p| matches!(p, Placed::Table(_))) else {
        return;
    };
    for item in &mut placed[..last] {
        if let Placed::Object(object) = item {
            object.behind = true;
        }
    }
}

/// A shape Word can draw itself: no gradient, pattern or turn.
fn plain(shape: &ShapeItem) -> bool {
    shape.gradient.is_none()
        && shape.fill_pattern.is_none()
        && shape.stroke_pattern.is_none()
        && shape.rotation.is_none()
}

/// The box an item covers, grown by `pad`; for a turned item the box of its turned corners.
fn turned_box(item: &RenderItem, pad: f32) -> Rect {
    let rect = item_rect(item);
    let rotation = match item {
        RenderItem::TextBlock(block) => block.rotation,
        RenderItem::Image(image) => image.rotation,
        RenderItem::Shape(shape) => shape.rotation,
        RenderItem::Table(_) => None,
    };
    let corners = [
        (rect.x, rect.y),
        (rect.right(), rect.y),
        (rect.x, rect.bottom()),
        (rect.right(), rect.bottom()),
    ];
    let turned: Vec<(f32, f32)> = match rotation {
        Some(rotation) => {
            let [xx, yx, xy, yy, dx, dy] = rotation.matrix();
            corners
                .iter()
                .map(|&(x, y)| (xx * x + xy * y + dx, yx * x + yy * y + dy))
                .collect()
        }
        None => corners.to_vec(),
    };
    let (left, top, right, bottom) = turned.iter().fold(
        (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
        |(left, top, right, bottom), &(x, y)| (left.min(x), top.min(y), right.max(x), bottom.max(y)),
    );
    Rect {
        x: left - pad,
        y: top - pad,
        width: right - left + 2.0 * pad,
        height: bottom - top + 2.0 * pad,
    }
}

#[cfg(test)]
#[path = "page_items_test.rs"]
mod tests;
