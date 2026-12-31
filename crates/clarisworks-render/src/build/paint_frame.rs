//! A paint frame: a painting zone shown by a frame in another kind of document, or inline in
//! text (the stationery introductions' tool icons). AppleWorks shows the painting at one pixel
//! a point from the frame's top-left corner, past the bitmap's one-pixel border, and cuts it
//! at the frame's edges; it does not scale it to the frame (ADR 0068). Public `Collection`:
//! 38 × 38 bitmaps in 21 × 21 frames print their 21-pixel icons 21 points wide; scaled, they
//! came out half that. 189 public frames are their bitmap less the border, 404 smaller.

use crate::model::{ImageItem, Rect, RenderItem, RgbaImage};
use clarisworks::Document;

/// The paint frame of zone `zone_id` in `rect`; `None` when the zone holds no bitmap.
#[must_use]
pub fn paint_frame_item(doc: &Document, zone_id: u16, rect: Rect) -> Option<RenderItem> {
    let bitmap = doc.bitmaps.iter().find(|b| b.zone_id == zone_id)?;
    let image = RgbaImage {
        width: bitmap.width,
        height: bitmap.height,
        pixels: bitmap.to_rgba(),
        jpeg: None,
        pdf: None,
    };
    let (image, rect) = shown_part(&image, rect)?;
    Some(RenderItem::Image(ImageItem {
        rect,
        image,
        rotation: None,
        mirrored: false,
    }))
}

/// The pixels a frame shows, inside the border and cut to the frame, and where they go.
fn shown_part(image: &RgbaImage, rect: Rect) -> Option<(RgbaImage, Rect)> {
    let inner = |side: u32| side.saturating_sub(2);
    let fit = |frame: f32, side: u32| {
        // Frame sides are a few thousand points at most; whole pixels, exact in f32.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let frame = frame.round().max(0.0) as u32;
        frame.min(inner(side))
    };
    let (width, height) = (fit(rect.width, image.width), fit(rect.height, image.height));
    if width == 0 || height == 0 {
        return None;
    }
    let row = image.width as usize * 4;
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 1..=height as usize {
        let start = y * row + 4;
        pixels.extend_from_slice(image.pixels.get(start..start + width as usize * 4)?);
    }
    // Whole pixels, exact in f32.
    #[allow(clippy::cast_precision_loss)]
    let shown = Rect {
        width: width as f32,
        height: height as f32,
        ..rect
    };
    let part = RgbaImage {
        width,
        height,
        pixels,
        jpeg: None,
        pdf: None,
    };
    Some((part, shown))
}

#[cfg(test)]
mod tests {
    use super::shown_part;
    use crate::model::{Rect, RgbaImage};

    /// A `side` × `side` image whose pixel (x, y) has red x and green y.
    fn ramp(side: u8) -> RgbaImage {
        let pixels = (0..side)
            .flat_map(|y| (0..side).flat_map(move |x| [x, y, 0, 255]))
            .collect();
        RgbaImage {
            width: u32::from(side),
            height: u32::from(side),
            pixels,
            jpeg: None,
            pdf: None,
        }
    }

    fn rect(width: f32, height: f32) -> Rect {
        Rect {
            x: 10.0,
            y: 20.0,
            width,
            height,
        }
    }

    #[test]
    fn a_smaller_frame_shows_the_top_left_of_the_painting_unscaled() {
        let (part, at) = shown_part(&ramp(38), rect(21.0, 19.0)).unwrap();
        assert_eq!((part.width, part.height), (21, 19));
        assert_eq!((at.x, at.y, at.width, at.height), (10.0, 20.0, 21.0, 19.0));
        assert_eq!(&part.pixels[..4], &[1, 1, 0, 255]); // past the border
        let last = part.pixels.len() - 4;
        assert_eq!(&part.pixels[last..], &[21, 19, 0, 255]);
    }

    #[test]
    fn a_frame_as_large_as_the_painting_shows_it_inside_its_border() {
        let (part, at) = shown_part(&ramp(10), rect(9.6, 30.0)).unwrap();
        assert_eq!((part.width, part.height, at.width, at.height), (8, 8, 8.0, 8.0));
        assert!(shown_part(&ramp(2), rect(5.0, 5.0)).is_none());
    }
}
