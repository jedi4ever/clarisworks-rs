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

/// Decodes PICT data (without the 512-byte file header) to RGBA pixels.
#[must_use]
pub fn decode_pict(data: &[u8]) -> Option<RgbaImage> {
    let mut quicktime = ClarisQuickTime::default();
    let image = oxideav_pict::decode_with_quicktime(data, &DecodeOptions::default(), &mut quicktime).ok()?;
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
