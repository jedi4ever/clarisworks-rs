//! Pages of hand-made items written by `write_pdf` and drawn back to pixels (hayro, 2 pixels
//! per point of a 100 x 100 point page), for the PDF writer tests.
// Shared by several test files; not every one uses every helper.
#![allow(dead_code)]

use clarisworks_render::internals::pict::{rasterize_pdf, PdfResolution};
use clarisworks_render::model::{PageSize, Rect, RenderItem, RenderPage, TextBlock, TextLine, TextSegment};
use clarisworks_render::style::{Rgb, TextStyle};
use clarisworks_render::write_pdf;

pub const RED: Rgb = Rgb {
    red: 255,
    green: 0,
    blue: 0,
};
pub const BLUE: Rgb = Rgb {
    red: 0,
    green: 0,
    blue: 255,
};

pub fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

pub fn page(items: Vec<RenderItem>, clip: Option<Rect>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 100.0,
            height: 100.0,
        },
        items,
        clip,
    }
}

/// The page drawn back: its RGBA pixels, 200 x 200.
pub fn pixels(page: RenderPage) -> Vec<[u8; 4]> {
    let pdf = write_pdf(&[page]).unwrap();
    let image = rasterize_pdf(
        &pdf,
        PdfResolution::Frame {
            width: 100.0,
            height: 100.0,
        },
    )
    .unwrap();
    assert_eq!((image.width, image.height), (200, 200));
    image.pixels.chunks(4).map(|p| p.try_into().unwrap()).collect()
}

/// The page drawn back: a function giving the RGBA pixel at a point.
pub fn drawn(page: RenderPage) -> impl Fn(f32, f32) -> [u8; 4] {
    let pixels = pixels(page);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // points on the page
    move |x, y| pixels[(y * 2.0) as usize * 200 + (x * 2.0) as usize]
}

/// An opaque pixel of exactly `colour`.
pub fn is(colour: Rgb) -> impl Fn([u8; 4]) -> bool {
    move |p| p[3] > 200 && [p[0], p[1], p[2]] == [colour.red, colour.green, colour.blue]
}

/// A dark, mostly opaque pixel (text ink).
pub fn inked(p: [u8; 4]) -> bool {
    p[3] > 128 && p[0] < 100 && p[1] < 100 && p[2] < 100
}

/// One line of `text` from `x`, `width` points wide, on `baseline`.
pub fn text_block(text: &str, x: f32, baseline: f32, style: TextStyle) -> TextBlock {
    TextBlock {
        rect: rect(x, baseline - style.size, 100.0, style.size * 1.2),
        lines: vec![TextLine {
            baseline,
            segments: vec![TextSegment {
                x,
                width: 80.0,
                text: text.into(),
                style,
                inline: None,
                field: None,
            }],
        }],
        rotation: None,
    }
}

/// Pixel columns and rows (in pixels) that hold ink: (left, right, top, bottom).
pub fn ink_box(pixels: &[[u8; 4]]) -> Option<(usize, usize, usize, usize)> {
    let inked: Vec<(usize, usize)> = (0..pixels.len())
        .filter(|&i| inked(pixels[i]))
        .map(|i| (i % 200, i / 200))
        .collect();
    let xs = inked.iter().map(|p| p.0);
    let ys = inked.iter().map(|p| p.1);
    Some((xs.clone().min()?, xs.max()?, ys.clone().min()?, ys.max()?))
}
