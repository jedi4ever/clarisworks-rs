//! Pictures: QuickDraw PICT decoded to RGBA (`crate::pict`), and media blocks as items.

use super::picture_cache::decode_cached;
use super::reading_order::MediaBlock;
use crate::model::{ImageItem, Rect, RenderItem, RgbaImage, ShapeGeometry, ShapeItem};
pub use crate::pict::{decode_pict, decode_picture};
use crate::style::Rgb;
use clarisworks::Picture;

/// Outline colour of a picture that could not be decoded.
const PLACEHOLDER_GREY: Rgb = Rgb {
    red: 160,
    green: 160,
    blue: 160,
};

/// A decoded image drawn into `rect`; a grey outline when there is none.
#[must_use]
pub fn image_or_placeholder(image: Option<RgbaImage>, rect: Rect) -> RenderItem {
    match image {
        Some(image) => RenderItem::Image(ImageItem {
            rect,
            image,
            rotation: None,
            mirrored: false,
        }),
        None => RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Rectangle(rect),
            fill: None,
            stroke: Some(PLACEHOLDER_GREY),
            stroke_width: 1.0,
            gradient: None,
            fill_pattern: None,
            stroke_pattern: None,
            rotation: None,
        }),
    }
}

/// A parsed picture drawn into `rect` (for the frame-layout hook).
#[must_use]
pub fn picture_item(picture: &Picture, rect: Rect) -> RenderItem {
    image_or_placeholder(decode_cached(picture), rect)
}

/// The media's natural size in points (QuickDraw frames are 72 per inch), shrunk to fit
/// `area` with its aspect ratio kept.
#[must_use]
pub fn fitted_size(media: &MediaBlock, area: Rect) -> (f32, f32) {
    let (width, height) = (media.width.max(1.0), media.height.max(1.0));
    let scale = (area.width / width).min(area.height / height).min(1.0);
    (width * scale, height * scale)
}
