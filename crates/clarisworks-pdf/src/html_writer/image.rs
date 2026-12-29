//! Raster images as `data:` URIs, so the page needs no other file: JPEG payloads as they
//! are (unless far larger than their frame), decoded pixels as PNG shrunk to the size they
//! are shown at (`image_scale`).

use super::image_scale::fit_to_frame;
use crate::model::{Rect, RgbaImage};

/// The image shown in `frame` as a data URI: its JPEG bytes when it has them (unless the
/// picture shrunk to its frame is smaller even as raw RGB, the most a PNG of it takes), else
/// PNG of the picture shrunk to its frame.
#[must_use]
pub fn data_uri(image: &RgbaImage, frame: Rect) -> Option<String> {
    let smaller = fit_to_frame(image, frame);
    match (&image.jpeg, smaller) {
        (Some(jpeg), Some(smaller)) if raw_rgb_size(&smaller) < jpeg.len() => png_data_uri(&smaller),
        (Some(jpeg), _) => Some(format!("data:image/jpeg;base64,{}", base64(jpeg))),
        (None, Some(smaller)) => png_data_uri(&smaller),
        (None, None) => png_data_uri(image),
    }
}

fn raw_rgb_size(image: &RgbaImage) -> usize {
    usize::try_from(u64::from(image.width) * u64::from(image.height) * 3).unwrap_or(usize::MAX)
}

/// The image as a PNG data URI; `None` when the pixel buffer does not match its size.
#[must_use]
pub fn png_data_uri(image: &RgbaImage) -> Option<String> {
    let png = encode_png(image)?;
    Some(format!("data:image/png;base64,{}", base64(&png)))
}

/// Encodes the pixels as an 8-bit PNG (`png` crate, already used by the CLI): RGB when
/// every pixel is opaque, else RGBA.
fn encode_png(image: &RgbaImage) -> Option<Vec<u8>> {
    let expected = u64::from(image.width) * u64::from(image.height) * 4;
    if image.width == 0 || image.height == 0 || image.pixels.len() as u64 != expected {
        return None;
    }
    let opaque = image.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer;
    if opaque {
        encoder.set_color(png::ColorType::Rgb);
        writer = encoder.write_header().ok()?;
        let rgb: Vec<u8> = image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        writer.write_image_data(&rgb).ok()?;
    } else {
        encoder.set_color(png::ColorType::Rgba);
        writer = encoder.write_header().ok()?;
        writer.write_image_data(&image.pixels).ok()?;
    }
    writer.finish().ok()?;
    Some(out)
}

/// Standard base64 (RFC 4648, with `=` padding).
#[must_use]
pub fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let bytes = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let group = u32::from(bytes[0]) << 16 | u32::from(bytes[1]) << 8 | u32::from(bytes[2]);
        for index in 0..4 {
            if index <= chunk.len() {
                let six = (group >> (18 - 6 * index)) & 0x3f;
                out.push(char::from(ALPHABET[six as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64_like_rfc_4648() {
        for (input, expected) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="),
            (b"foobar", "Zm9vYmFy"),
            (&[0xff, 0xfe, 0xfd], "//79"),
        ] {
            assert_eq!(base64(input), expected);
        }
    }

    #[test]
    fn writes_a_png_data_uri() {
        let image = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![255, 0, 0, 255, 0, 0, 255, 128],
            jpeg: None,
        };
        let uri = png_data_uri(&image).unwrap();
        // "\x89PNG\r\n\x1a\n" in base64.
        assert!(uri.starts_with("data:image/png;base64,iVBORw0KGgo"), "{uri}");
    }

    #[test]
    fn refuses_mismatched_pixel_buffers() {
        let image = RgbaImage {
            width: 3,
            height: 3,
            pixels: vec![0; 8],
            jpeg: None,
        };
        assert_eq!(png_data_uri(&image), None);
        let empty = RgbaImage {
            width: 0,
            height: 5,
            pixels: vec![],
            jpeg: None,
        };
        assert_eq!(png_data_uri(&empty), None);
    }

    fn photo(jpeg_len: usize) -> RgbaImage {
        RgbaImage {
            width: 400,
            height: 200,
            pixels: vec![200; 400 * 200 * 4],
            jpeg: Some(std::sync::Arc::new(vec![0xff; jpeg_len])),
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
    fn a_jpeg_much_larger_than_its_frame_becomes_a_small_png() {
        let uri = data_uri(&photo(1_000_000), frame(50.0, 25.0)).unwrap();
        assert!(uri.starts_with("data:image/png;"), "{}", &uri[..30]);
    }

    #[test]
    fn a_jpeg_that_fits_its_frame_stays_jpeg() {
        let fits = data_uri(&photo(1_000_000), frame(400.0, 200.0)).unwrap();
        assert!(fits.starts_with("data:image/jpeg;"));
        let small_file = data_uri(&photo(10_000), frame(50.0, 25.0)).unwrap();
        assert!(
            small_file.starts_with("data:image/jpeg;"),
            "the JPEG is already smaller"
        );
    }
}
