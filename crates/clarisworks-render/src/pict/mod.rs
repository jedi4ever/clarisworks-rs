//! QuickDraw PICT to RGBA with `oxideav-pict`, adding the QuickTime
//! image codecs ClarisWorks pictures use that the crate leaves to callers,
//! and the `QTIM` records of QuickTime picture objects.

mod jpeg;
mod pdf_picture;
mod pdf_raster;
mod quicktime_tiff;

use crate::model::RgbaImage;
use clarisworks::{Picture, PictureFormat};
pub use jpeg::decode_jpeg;
use oxideav_pict::{
    DecodeOptions, DecodedQuickTimeImage, DefaultQuickTimeDecoder, ImageDescription, PictError,
    QuickTimeImageDecoder,
};
use pdf_picture::pdf_picture;
pub use pdf_raster::{rasterize_pdf, PdfResolution, MAX_PDF_PIXELS};
use quicktime_tiff::decode_uncompressed_tiff;

/// QuickTime codecs a PICT's image may use and still be drawn: `'raw '`
/// (the crate's own), `'tiff'` and `'jpeg'` (ours). Other codecs make the
/// crate draw an opaque black canvas (upstream P3), so such pictures are not
/// decoded at all.
pub const DECODED_QUICKTIME_CODECS: [&str; 3] = ["raw ", "tiff", "jpeg"];

/// QuickTime image codecs: `'tiff'` and `'jpeg'` here, the rest (`'raw '`, …)
/// through the crate's default chain. Without a `'tiff'` decoder the crate leaves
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
        let (width, height, rgba) = match &description.codec {
            b"tiff" => {
                let image = decode_uncompressed_tiff(data).ok_or_else(|| {
                    PictError::unsupported("QuickTime 'tiff' image is not baseline uncompressed")
                })?;
                (image.width, image.height, image.rgba)
            }
            b"jpeg" => {
                let image = decode_jpeg(data)
                    .ok_or_else(|| PictError::unsupported("QuickTime 'jpeg' image does not decode"))?;
                (image.width, image.height, image.pixels)
            }
            _ => return self.fallback.decode_image(description, data),
        };
        DecodedQuickTimeImage::new(width, height, rgba)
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
        jpeg: None,
        pdf: None,
    })
}

/// Decodes any parsed picture: PICT data, or the JPEG of a `QTIM` record.
/// `None` when it does not decode or its QuickTime codec has no decoder
/// (callers draw a placeholder and warn, never a black box).
#[must_use]
pub fn decode_picture(picture: &Picture) -> Option<RgbaImage> {
    match (picture.format, &picture.quicktime) {
        (PictureFormat::QuickTimeRecord, Some(image)) if image.is_jpeg() => {
            decode_jpeg(picture.quicktime_payload()?)
        }
        (PictureFormat::QuickTimeRecord, Some(image)) if image.codec == "PDF " => {
            pdf_picture(picture.quicktime_payload()?)
        }
        (PictureFormat::QuickTimeRecord, _) => None,
        (PictureFormat::Pict, Some(image)) if !DECODED_QUICKTIME_CODECS.contains(&image.codec.as_str()) => {
            None
        }
        (PictureFormat::Pict, _) => decode_pict(&picture.data),
    }
}

#[cfg(test)]
#[path = "quicktime_test.rs"]
mod tests;

#[cfg(test)]
#[path = "source_resolution_test.rs"]
mod source_resolution_tests;

#[cfg(test)]
#[path = "jpeg_test.rs"]
mod jpeg_tests;
