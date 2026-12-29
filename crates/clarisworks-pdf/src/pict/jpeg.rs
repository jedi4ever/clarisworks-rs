//! JPEG image data (QuickTime `'jpeg'` and `QTIM` `'JPG '` images) to RGBA
//! with `zune-jpeg` (ADR 0021). The JPEG bytes stay with the pixels so the
//! PDF and HTML writers can embed them as they are.

use crate::model::RgbaImage;
use std::sync::Arc;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

/// Largest side accepted, as in the JPEG frame header's 16-bit fields.
const MAX_SIDE: usize = u16::MAX as usize;

/// The decoded image with its JPEG bytes, or `None` when the data does not
/// decode (or decodes to a buffer that does not match its size).
#[must_use]
pub fn decode_jpeg(data: &[u8]) -> Option<RgbaImage> {
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(MAX_SIDE)
        .set_max_height(MAX_SIDE);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(data), options);
    let pixels = decoder.decode().ok()?;
    let (width, height) = decoder.dimensions()?;
    let (width, height) = (u32::try_from(width).ok()?, u32::try_from(height).ok()?);
    let expected = usize::try_from(u64::from(width) * u64::from(height) * 4).ok()?;
    (width > 0 && height > 0 && pixels.len() == expected).then(|| RgbaImage {
        width,
        height,
        pixels,
        jpeg: Some(Arc::new(data.to_vec())),
        pdf: None,
    })
}
