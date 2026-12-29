//! Pictures shrunk to the size they are shown at before they are encoded into the page:
//! at most [`PIXELS_PER_POINT`] pixels per point of their frame (sharp on high-density
//! screens), by averaging whole blocks of source pixels. Smaller images stay as they are.

use crate::model::{Rect, RgbaImage};

/// Pixels kept per point of the frame.
pub const PIXELS_PER_POINT: f32 = 2.0;

/// The image scaled down to fit `frame` at [`PIXELS_PER_POINT`]; `None` when it already
/// fits (or the pixel buffer does not match its size).
#[must_use]
pub fn fit_to_frame(image: &RgbaImage, frame: Rect) -> Option<RgbaImage> {
    let limit = |points: f32| -> u32 {
        // Frame sizes are page-sized at most, far below u32::MAX.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = (points.abs() * PIXELS_PER_POINT).ceil().max(1.0) as u32;
        pixels
    };
    let expected = u64::from(image.width) * u64::from(image.height) * 4;
    if image.pixels.len() as u64 != expected || image.width == 0 || image.height == 0 {
        return None;
    }
    let (max_w, max_h) = (limit(frame.width), limit(frame.height));
    if image.width <= max_w && image.height <= max_h {
        return None;
    }
    let (width, height) = (image.width.min(max_w), image.height.min(max_h));
    Some(RgbaImage {
        width,
        height,
        pixels: box_average(image, width, height),
        jpeg: None,
        pdf: None,
    })
}

/// Each target pixel is the mean of the source pixels it covers.
fn box_average(image: &RgbaImage, width: u32, height: u32) -> Vec<u8> {
    let (sw, sh) = (u64::from(image.width), u64::from(image.height));
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..u64::from(height) {
        let (y0, y1) = (
            y * sh / u64::from(height),
            ((y + 1) * sh / u64::from(height)).max(y * sh / u64::from(height) + 1),
        );
        for x in 0..u64::from(width) {
            let (x0, x1) = (
                x * sw / u64::from(width),
                ((x + 1) * sw / u64::from(width)).max(x * sw / u64::from(width) + 1),
            );
            let mut sum = [0u64; 4];
            for sy in y0..y1.min(sh) {
                // Indexes are bounded by the pixel buffer, which fits in memory.
                #[allow(clippy::cast_possible_truncation)]
                let row = (sy * sw * 4) as usize;
                for sx in x0..x1.min(sw) {
                    #[allow(clippy::cast_possible_truncation)]
                    let at = row + (sx * 4) as usize;
                    for (total, value) in sum.iter_mut().zip(&image.pixels[at..at + 4]) {
                        *total += u64::from(*value);
                    }
                }
            }
            let count = (y1.min(sh) - y0) * (x1.min(sw) - x0);
            // A mean of u8 values fits in u8.
            #[allow(clippy::cast_possible_truncation)]
            out.extend(sum.iter().map(|total| (total / count.max(1)) as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(width: u32, height: u32) -> RgbaImage {
        let pixels = (0..width * height)
            .flat_map(|i| {
                if i % 2 == 0 {
                    [0, 0, 0, 255]
                } else {
                    [255, 255, 255, 255]
                }
            })
            .collect();
        RgbaImage {
            width,
            height,
            pixels,
            jpeg: None,
            pdf: None,
        }
    }

    fn frame(width: f32, height: f32) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            width,
            height,
        }
    }

    #[test]
    fn an_image_larger_than_twice_its_frame_is_scaled_down() {
        let scaled = fit_to_frame(&image(400, 200), frame(50.0, 25.0)).unwrap();
        assert_eq!((scaled.width, scaled.height), (100, 50));
        assert_eq!(scaled.pixels.len(), 100 * 50 * 4);
        // Alternating black and white columns average to grey.
        assert_eq!(&scaled.pixels[..4], &[127, 127, 127, 255]);
    }

    #[test]
    fn small_images_are_left_alone() {
        assert_eq!(fit_to_frame(&image(10, 10), frame(50.0, 25.0)), None);
        assert_eq!(fit_to_frame(&image(100, 50), frame(50.0, 25.0)), None);
    }

    #[test]
    fn only_the_side_that_is_too_large_shrinks() {
        let scaled = fit_to_frame(&image(30, 400), frame(50.0, 100.0)).unwrap();
        assert_eq!((scaled.width, scaled.height), (30, 200));
    }
}
