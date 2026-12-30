//! Raster images as `data:` URIs, so the page needs no other file. [`HtmlImages::Original`]
//! (the default: `cwk html`, WASM, downloads) keeps every stored pixel and JPEG bytes as they
//! are; [`HtmlImages::FitToFrame`] (the viewer's screen rendering) shrinks pictures to the
//! size they are shown at (`image_scale`). QuickTime `'PDF '` pictures are drawn as pixels
//! at the mode's resolution (`rasterize_pdf`, ADR 0047).

use super::escape::num;
use super::image_scale::fit_to_frame;
use crate::model::{ImageItem, Rect, RgbaImage};
use crate::pict::{rasterize_pdf, PdfResolution};

/// How pictures are encoded into the HTML.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum HtmlImages {
    /// Full resolution: stored JPEG bytes as they are, else PNG of every decoded pixel.
    #[default]
    Original,
    /// For display only: at most two pixels per frame point (much smaller pages).
    FitToFrame,
}

/// The image shown in `frame` as a data URI. With [`HtmlImages::FitToFrame`]: its JPEG bytes
/// when it has them (unless the picture shrunk to its frame is smaller even as raw RGB, the
/// most a PNG of it takes), else PNG of the picture shrunk to its frame. A PDF picture is PNG
/// of its page drawn at full resolution ([`HtmlImages::Original`]) or at two pixels per frame
/// point; its grey stand-in when the page does not draw.
#[must_use]
pub fn data_uri(image: &RgbaImage, frame: Rect, images: HtmlImages) -> Option<String> {
    if let Some(pdf) = &image.pdf {
        let resolution = match images {
            HtmlImages::Original => PdfResolution::Full,
            HtmlImages::FitToFrame => PdfResolution::Frame {
                width: frame.width,
                height: frame.height,
            },
        };
        if let Some(page) = rasterize_pdf(pdf, resolution) {
            return png_data_uri(&page);
        }
    }
    let smaller = match images {
        HtmlImages::Original => None,
        HtmlImages::FitToFrame => fit_to_frame(image, frame),
    };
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

/// `;transform-origin:…;transform:…` turning and mirroring an image as its item says (CSS
/// turns clockwise for positive angles, AppleWorks counter-clockwise); empty when upright.
#[must_use]
pub fn transform_style(item: &ImageItem) -> String {
    let mut transforms = Vec::new();
    if let Some(turn) = &item.rotation {
        transforms.push(format!("rotate({}deg)", num(-turn.degrees)));
    }
    if item.mirrored {
        transforms.push("scaleX(-1)".to_string());
    }
    if transforms.is_empty() {
        return String::new();
    }
    let r = item.rect;
    let (cx, cy) = item
        .rotation
        .map_or((r.x + r.width / 2.0, r.y + r.height / 2.0), |t| t.centre);
    format!(
        ";transform-origin:{}pt {}pt;transform:{}",
        num(cx - r.x),
        num(cy - r.y),
        transforms.join(" ")
    )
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
#[path = "image_test.rs"]
mod tests;
