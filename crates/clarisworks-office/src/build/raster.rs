//! Items Word has no equivalent for (gradients, patterns, turned shapes, inline graphics made
//! of several parts) as one PNG: drawn with our own PDF writer on a page the size of their box
//! and rasterised at two pixels per point (transparent where nothing is painted).

use crate::docx::model::Picture;
use clarisworks_render::internals::inline_object::translated;
use clarisworks_render::internals::pict::{rasterize_pdf, PdfResolution};
use clarisworks_render::model::{PageSize, Rect, RenderItem, RenderPage, RgbaImage};
use clarisworks_render::{encode_png, write_pdf};

/// `items` (page coordinates) inside `rect` as one picture of `rect`'s size; `None` when
/// the box is empty or the drawing fails.
#[must_use]
pub fn raster_picture(items: &[RenderItem], rect: Rect) -> Option<Picture> {
    if rect.width < 0.5 || rect.height < 0.5 {
        return None;
    }
    let moved: Vec<RenderItem> = items
        .iter()
        .map(|item| translated(item, -rect.x, -rect.y))
        .collect();
    let page = RenderPage {
        size: PageSize {
            width: rect.width,
            height: rect.height,
        },
        items: moved,
        clip: None,
    };
    let pdf = write_pdf(&[page]).ok()?;
    let image = rasterize_pdf(
        &pdf,
        PdfResolution::Frame {
            width: rect.width,
            height: rect.height,
        },
    )?;
    picture_of(&image, rect.width, rect.height)
}

/// A decoded image as a picture shown at `width` x `height` points: its JPEG stream when it
/// has one, else its pixels as PNG; a PDF picture is drawn as pixels first.
#[must_use]
pub fn picture_of(image: &RgbaImage, width: f32, height: f32) -> Option<Picture> {
    if let Some(jpeg) = &image.jpeg {
        return Some(Picture {
            bytes: jpeg.to_vec(),
            jpeg: true,
            width,
            height,
        });
    }
    if let Some(pdf) = &image.pdf {
        let drawn = rasterize_pdf(pdf, PdfResolution::Frame { width, height })?;
        return picture_of(&drawn, width, height);
    }
    let bytes = encode_png(image).ok()?;
    Some(Picture {
        bytes,
        jpeg: false,
        width,
        height,
    })
}

/// The rectangle an item covers (a shape's outline box without its pen).
#[must_use]
pub fn item_rect(item: &RenderItem) -> Rect {
    use clarisworks_render::model::ShapeGeometry;
    match item {
        RenderItem::TextBlock(block) => block.rect,
        RenderItem::Image(image) => image.rect,
        RenderItem::Table(table) => table.rect,
        RenderItem::Shape(shape) => match &shape.geometry {
            ShapeGeometry::Rectangle(rect)
            | ShapeGeometry::Oval(rect)
            | ShapeGeometry::RoundRect { rect, .. } => *rect,
            ShapeGeometry::Line { from, to } => points_box(&[*from, *to]),
            ShapeGeometry::Polyline { points, .. } => points_box(points),
        },
    }
}

fn points_box(points: &[(f32, f32)]) -> Rect {
    let (mut l, mut t, mut r, mut b) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for (x, y) in points {
        (l, t, r, b) = (l.min(*x), t.min(*y), r.max(*x), b.max(*y));
    }
    if l > r {
        return Rect::default();
    }
    Rect {
        x: l,
        y: t,
        width: r - l,
        height: b - t,
    }
}

#[cfg(test)]
#[path = "raster_test.rs"]
mod tests;
