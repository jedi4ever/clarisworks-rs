//! Pictures: QuickDraw PICT decoded to RGBA with `oxideav-pict`, and media blocks as items.

use super::reading_order::MediaBlock;
use crate::model::{ImageItem, Rect, RenderItem, RgbaImage, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::Picture;

/// Outline colour of a picture that could not be decoded.
const PLACEHOLDER_GREY: Rgb = Rgb {
    red: 160,
    green: 160,
    blue: 160,
};

/// Largest canvas a picture is decoded at its source resolution (pixels); bigger ones are
/// decoded at their 72 dpi frame.
const MAX_SOURCE_PIXELS: u64 = 16_000_000;

/// Decodes PICT data (without the 512-byte file header) to RGBA pixels. Pictures with an
/// extended header are drawn on their source rectangle (their native resolution), which
/// the caller scales into the frame (`docs/format/pictures.md`).
#[must_use]
pub fn decode_pict(data: &[u8]) -> Option<RgbaImage> {
    let data = clarisworks::at_source_resolution(data, MAX_SOURCE_PIXELS);
    let image = oxideav_pict::decode(&data).ok()?;
    let pixels = image.to_rgba8();
    let (width, height) = (image.width(), image.height());
    let expected = usize::try_from(u64::from(width) * u64::from(height) * 4).ok()?;
    (width > 0 && height > 0 && pixels.len() == expected).then_some(RgbaImage {
        width,
        height,
        pixels,
    })
}

/// A decoded image drawn into `rect`; a grey outline when there is none.
#[must_use]
pub fn image_or_placeholder(image: Option<RgbaImage>, rect: Rect) -> RenderItem {
    match image {
        Some(image) => RenderItem::Image(ImageItem { rect, image }),
        None => RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Rectangle(rect),
            fill: None,
            stroke: Some(PLACEHOLDER_GREY),
            stroke_width: 1.0,
        }),
    }
}

/// A parsed picture drawn into `rect` (for the frame-layout hook).
#[must_use]
pub fn picture_item(picture: &Picture, rect: Rect) -> RenderItem {
    image_or_placeholder(decode_pict(&picture.data), rect)
}

/// The media's natural size in points (QuickDraw frames are 72 per inch), shrunk to fit
/// `area` with its aspect ratio kept.
#[must_use]
pub fn fitted_size(media: &MediaBlock, area: Rect) -> (f32, f32) {
    let (width, height) = (media.width.max(1.0), media.height.max(1.0));
    let scale = (area.width / width).min(area.height / height).min(1.0);
    (width * scale, height * scale)
}

#[cfg(test)]
#[path = "pictures_test.rs"]
mod tests;
