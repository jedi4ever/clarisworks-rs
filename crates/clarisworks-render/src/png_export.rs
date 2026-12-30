//! PNG files for pictures and painting bitmaps, as `cwk images` and the web viewer's picture
//! downloads write them: 8-bit RGBA, every decoded pixel, no other chunk (ADR 0037). The
//! HTML writer's `data:` URIs use their own encoding (RGB when every pixel is opaque) and are
//! unaffected.
//!
//! ```
//! use clarisworks_render::{encode_png, RgbaImage};
//!
//! let red = RgbaImage { width: 1, height: 1, pixels: vec![255, 0, 0, 255], jpeg: None, pdf: None };
//! let png = encode_png(&red)?;
//! assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
//! # Ok::<(), clarisworks_render::RenderError>(())
//! ```

use crate::model::RgbaImage;
use crate::pict::{decode_picture, rasterize_pdf, PdfResolution};
use crate::RenderError;
use clarisworks::{Bitmap, Picture};

/// Encodes `image`'s pixels as an 8-bit RGBA PNG file (its `jpeg` and `pdf` are ignored).
///
/// # Errors
///
/// [`RenderError::Png`] when `pixels` is not `width * height * 4` bytes or a side is 0.
pub fn encode_png(image: &RgbaImage) -> Result<Vec<u8>, RenderError> {
    rgba_png(image.width, image.height, &image.pixels)
}

/// Decodes `picture` ([`decode_picture`]) and encodes it as PNG ([`encode_png`]): what
/// `cwk images` writes for a PICT. A QuickTime `'PDF '` picture is its first page drawn at
/// full resolution (300 dpi, or finer for a finer image, ADR 0047).
///
/// # Errors
///
/// [`RenderError::UndecodablePicture`] when the picture does not decode (or its PDF page does
/// not draw) or its QuickTime codec has no decoder; [`RenderError::Png`] as [`encode_png`].
pub fn picture_png(picture: &Picture) -> Result<Vec<u8>, RenderError> {
    let image = decode_picture(picture).ok_or(RenderError::UndecodablePicture)?;
    match &image.pdf {
        Some(pdf) => {
            encode_png(&rasterize_pdf(pdf, PdfResolution::Full).ok_or(RenderError::UndecodablePicture)?)
        }
        None => encode_png(&image),
    }
}

/// A painting bitmap ([`Bitmap::to_rgba`]) as PNG.
///
/// # Errors
///
/// [`RenderError::Png`] as [`encode_png`].
pub fn bitmap_png(bitmap: &Bitmap) -> Result<Vec<u8>, RenderError> {
    rgba_png(bitmap.width, bitmap.height, &bitmap.to_rgba())
}

fn rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, RenderError> {
    let failed = |e: png::EncodingError| RenderError::Png(e.to_string());
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(failed)?;
    writer.write_image_data(rgba).map_err(failed)?;
    writer.finish().map_err(failed)?;
    Ok(out)
}

#[cfg(test)]
#[path = "png_export_test.rs"]
mod tests;
