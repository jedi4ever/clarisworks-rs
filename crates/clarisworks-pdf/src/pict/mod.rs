//! QuickDraw PICT to RGBA with `oxideav-pict`, adding the QuickTime
//! image codecs ClarisWorks pictures use that the crate leaves to callers.

mod quicktime_tiff;

use crate::model::RgbaImage;
use oxideav_pict::{
    DecodeOptions, DecodedQuickTimeImage, DefaultQuickTimeDecoder, ImageDescription, PictError,
    QuickTimeImageDecoder,
};
use quicktime_tiff::decode_uncompressed_tiff;

/// QuickTime image codecs: `'tiff'` here, the rest (`'raw '`, …) through
/// the crate's default chain. Without a `'tiff'` decoder the crate leaves
/// such pictures undrawn; 125 private AppleWorks 6 pictures (52 documents
/// with 178 QuickTime pictures in all) came out as solid black squares.
#[derive(Default)]
struct ClarisQuickTime {
    fallback: DefaultQuickTimeDecoder,
}

impl QuickTimeImageDecoder for ClarisQuickTime {
    fn decode_image(
        &mut self,
        description: &ImageDescription,
        data: &[u8],
    ) -> oxideav_pict::Result<DecodedQuickTimeImage> {
        if description.codec != *b"tiff" {
            return self.fallback.decode_image(description, data);
        }
        let image = decode_uncompressed_tiff(data)
            .ok_or_else(|| PictError::unsupported("QuickTime 'tiff' image is not baseline uncompressed"))?;
        DecodedQuickTimeImage::new(image.width, image.height, image.rgba)
    }
}

/// Largest canvas a picture is decoded at its source resolution (pixels); bigger ones are
/// decoded at their 72 dpi frame.
const MAX_SOURCE_PIXELS: u64 = 16_000_000;

/// Decodes PICT data (without the 512-byte file header) to RGBA pixels. Pictures with an
/// extended version 2 header are drawn on their source rectangle (their native resolution:
/// `clarisworks::at_source_resolution`), which callers scale into the frame.
#[must_use]
pub fn decode_pict(data: &[u8]) -> Option<RgbaImage> {
    let data = clarisworks::at_source_resolution(data, MAX_SOURCE_PIXELS);
    let mut quicktime = ClarisQuickTime::default();
    let image = oxideav_pict::decode_with_quicktime(&data, &DecodeOptions::default(), &mut quicktime).ok()?;
    let pixels = image.to_rgba8();
    let (width, height) = (image.width(), image.height());
    let expected = usize::try_from(u64::from(width) * u64::from(height) * 4).ok()?;
    (width > 0 && height > 0 && pixels.len() == expected).then_some(RgbaImage {
        width,
        height,
        pixels,
    })
}

#[cfg(test)]
#[path = "quicktime_test.rs"]
mod tests;

#[cfg(test)]
#[path = "source_resolution_test.rs"]
mod source_resolution_tests;
