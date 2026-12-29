//! Raster images as `data:image/png;base64,...` URIs, so the page needs no other file.

use crate::model::RgbaImage;

/// The image as a data URI: its JPEG bytes when it has them, else PNG.
#[must_use]
pub fn data_uri(image: &RgbaImage) -> Option<String> {
    match &image.jpeg {
        Some(jpeg) => Some(format!("data:image/jpeg;base64,{}", base64(jpeg))),
        None => png_data_uri(image),
    }
}

/// The image as a PNG data URI; `None` when the pixel buffer does not match its size.
#[must_use]
pub fn png_data_uri(image: &RgbaImage) -> Option<String> {
    let png = encode_png(image)?;
    Some(format!("data:image/png;base64,{}", base64(&png)))
}

/// Encodes RGBA pixels as an 8-bit RGBA PNG (`png` crate, already used by the CLI).
fn encode_png(image: &RgbaImage) -> Option<Vec<u8>> {
    let expected = u64::from(image.width) * u64::from(image.height) * 4;
    if image.width == 0 || image.height == 0 || image.pixels.len() as u64 != expected {
        return None;
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&image.pixels).ok()?;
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
}
