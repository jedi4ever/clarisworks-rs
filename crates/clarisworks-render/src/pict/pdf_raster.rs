//! QuickTime `'PDF '` pictures as pixels, for the outputs that cannot hold a vector PDF page
//! (HTML, Markdown, SVG, PNG files): page 1 drawn by `hayro`, a pure-Rust PDF rasterizer,
//! with its `/Rotate` and crop box honoured (ADR 0047). The PDF writer keeps embedding the
//! page as vectors (ADR 0030).
//!
//! Hostile documents are bounded: only page 1 is drawn, at most [`MAX_PDF_PIXELS`] and
//! [`MAX_SIDE`] pixels a side; a document hayro refuses (or that makes it panic, on targets
//! that unwind) gives `None`, and callers keep the grey stand-in.

use crate::model::RgbaImage;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::object::{Name, Stream};
use hayro::hayro_syntax::page::Page;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::TRANSPARENT;
use hayro::vello_cpu::peniko::ImageAlphaType;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

/// Largest picture drawn, in pixels (a 160 MB RGBA buffer).
pub const MAX_PDF_PIXELS: u32 = 40_000_000;
/// Longest side drawn, in pixels (hayro's canvas sides are 16-bit).
pub const MAX_SIDE: f32 = 16_384.0;
/// Pixels per point at full resolution: 300 dpi.
const FULL_SCALE: f32 = 300.0 / 72.0;
/// Pixels per point of the frame for on-screen display (as `image_scale::PIXELS_PER_POINT`).
const FRAME_SCALE: f32 = 2.0;

/// How finely a PDF picture is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PdfResolution {
    /// For files and full-resolution pages: 300 dpi of the page, or the native pixel size of
    /// its largest image when that is finer, within [`MAX_PDF_PIXELS`].
    Full,
    /// For on-screen display: two pixels per point of the frame (`width` x `height` points)
    /// the picture is shown in.
    Frame {
        /// Frame width in points.
        width: f32,
        /// Frame height in points.
        height: f32,
    },
}

/// Page 1 of the PDF document `data` as unpremultiplied RGBA (transparent where the page
/// paints nothing), or `None` when it does not load or draw.
#[must_use]
pub fn rasterize_pdf(data: &[u8], resolution: PdfResolution) -> Option<RgbaImage> {
    if !data.starts_with(b"%PDF-") {
        return None;
    }
    catch_unwind(AssertUnwindSafe(|| draw_first_page(data, resolution))).ok()?
}

fn draw_first_page(data: &[u8], resolution: PdfResolution) -> Option<RgbaImage> {
    let pdf = Pdf::new(Arc::new(data.to_vec())).ok()?;
    let page = pdf.pages().first()?;
    let (width, height) = page.render_dimensions();
    let (x_scale, y_scale) = scales(page, width, height, resolution)?;
    let settings = PixmapSettings {
        x_scale,
        y_scale,
        bg_color: TRANSPARENT,
    };
    let pixmap = hayro::render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &settings,
    );
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    let pixels = pixmap.take_rgba8(ImageAlphaType::Alpha);
    let expected = usize::try_from(u64::from(width) * u64::from(height) * 4).ok()?;
    (width > 0 && height > 0 && pixels.len() == expected).then_some(RgbaImage {
        width,
        height,
        pixels,
        jpeg: None,
        pdf: None,
    })
}

/// Horizontal and vertical pixels per point for a `width` x `height` point (rotated) page,
/// capped by [`MAX_PDF_PIXELS`] and [`MAX_SIDE`]; at least one pixel a side.
fn scales(page: &Page<'_>, width: f32, height: f32, resolution: PdfResolution) -> Option<(f32, f32)> {
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return None;
    }
    let (mut x, mut y) = match resolution {
        PdfResolution::Full => {
            let scale = FULL_SCALE.max(image_scale(page, width.max(height)));
            (scale, scale)
        }
        PdfResolution::Frame {
            width: fw,
            height: fh,
        } => (
            (fw.abs() * FRAME_SCALE / width).max(f32::MIN_POSITIVE),
            (fh.abs() * FRAME_SCALE / height).max(f32::MIN_POSITIVE),
        ),
    };
    // f64 keeps the product exact enough for any f32 page size.
    let pixels = f64::from(width * x) * f64::from(height * y);
    let limit = f64::from(MAX_PDF_PIXELS);
    if pixels > limit {
        // The factor is in (0, 1): it only shrinks the scales.
        #[allow(clippy::cast_possible_truncation)]
        let shrink = (limit / pixels).sqrt() as f32 * 0.999;
        (x, y) = (x * shrink, y * shrink);
    }
    x = x.min(MAX_SIDE / width).max(1.0 / width);
    y = y.min(MAX_SIDE / height).max(1.0 / height);
    Some((x, y))
}

/// Pixels per point at which the page's largest directly placed image keeps all its pixels,
/// taking it as drawn across the page's longer side (`page_side` points). 0 without images.
fn image_scale(page: &Page<'_>, page_side: f32) -> f32 {
    let x_objects = &page.resources().x_objects;
    let mut largest = 0u32;
    for name in x_objects.keys() {
        let Some(stream) = x_objects.get::<Stream<'_>>(&*name) else {
            continue;
        };
        let dict = stream.dict();
        if dict.get::<Name<'_>>(b"Subtype").is_some_and(|s| &*s == b"Image") {
            let side = |key: &[u8]| dict.get::<u32>(key).unwrap_or(0);
            largest = largest.max(side(b"Width")).max(side(b"Height"));
        }
    }
    // Image sides are at most u32::MAX; f32 rounding is harmless for a scale.
    #[allow(clippy::cast_precision_loss)]
    let scale = largest as f32 / page_side;
    scale
}

#[cfg(test)]
#[path = "pdf_raster_test.rs"]
mod tests;
