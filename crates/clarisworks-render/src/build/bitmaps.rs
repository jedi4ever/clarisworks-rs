//! Painting bitmaps (`Document.bitmaps`) as images.
//!
//! A painting document's bitmaps are its content: each goes on its own page, at its natural
//! size (one pixel per point, ClarisWorks' 72 dpi) and shrunk to the content area when larger,
//! with its aspect ratio kept. Bitmaps inside other documents (paint frames in drawings, word
//! processing and databases) are graphics objects: the frame layout places them, not this.

use super::PlacedItem;
use crate::model::{ImageItem, Rect, RenderItem, RgbaImage};
use clarisworks::{Bitmap, Document, DocumentKind};

/// One image per bitmap of a painting document, from page 0 on.
#[must_use]
pub fn painting_items(doc: &Document, area: Rect) -> Vec<PlacedItem> {
    if doc.header.kind != DocumentKind::Painting {
        return Vec::new();
    }
    doc.bitmaps
        .iter()
        .filter_map(rgba_image)
        .enumerate()
        .map(|(page, image)| PlacedItem {
            page,
            item: RenderItem::Image(ImageItem {
                rect: fitted(&image, area),
                image,
                rotation: None,
                mirrored: false,
            }),
        })
        .collect()
}

/// A paint frame (a painting zone shown by a frame in another kind of document, or inline in
/// text) as an image filling `rect`; `None` when the zone holds no bitmap.
#[must_use]
pub fn paint_frame_item(doc: &Document, zone_id: u16, rect: Rect) -> Option<RenderItem> {
    let bitmap = doc.bitmaps.iter().find(|b| b.zone_id == zone_id)?;
    Some(RenderItem::Image(ImageItem {
        rect,
        image: RgbaImage {
            width: bitmap.width,
            height: bitmap.height,
            pixels: bitmap.to_rgba(),
            jpeg: None,
            pdf: None,
        },
        rotation: None,
        mirrored: false,
    }))
}

/// The bitmap's pixels, when they are a whole non-empty RGBA picture.
fn rgba_image(bitmap: &Bitmap) -> Option<RgbaImage> {
    let pixels = bitmap.to_rgba();
    let expected = usize::try_from(u64::from(bitmap.width) * u64::from(bitmap.height) * 4).ok()?;
    (bitmap.width > 0 && bitmap.height > 0 && pixels.len() == expected).then_some(RgbaImage {
        width: bitmap.width,
        height: bitmap.height,
        pixels,
        jpeg: None,
        pdf: None,
    })
}

/// The image at its natural size in the area's top-left corner, shrunk to fit.
fn fitted(image: &RgbaImage, area: Rect) -> Rect {
    // Bitmap sides are at most a few thousand pixels, exact in f32.
    #[allow(clippy::cast_precision_loss)]
    let (width, height) = (image.width as f32, image.height as f32);
    let scale = (area.width / width).min(area.height / height).min(1.0);
    Rect {
        x: area.x,
        y: area.y,
        width: width * scale,
        height: height * scale,
    }
}
