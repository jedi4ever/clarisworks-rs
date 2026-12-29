//! Text segments as PDF glyph runs, with underline and strike-through bars.

use super::KrillaFonts;
use crate::fonts::{FontSet, NOTDEF};
use crate::model::{TextBlock, TextSegment};
use crate::style::Rgb;
use krilla::geom::{PathBuilder, Point, Rect, Transform};
use krilla::num::NormalizedF32;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::text::{GlyphId, KrillaGlyph};

/// Underline offset below the baseline and bar thickness, in ems (typical Mac values).
const UNDERLINE_OFFSET: f32 = 0.12;
const BAR_THICKNESS: f32 = 0.05;
/// Strike-through height above the baseline, in ems.
const STRIKE_HEIGHT: f32 = 0.3;

/// Draws every line of `block`.
pub fn draw_text_block(
    surface: &mut Surface,
    block: &TextBlock,
    fonts: &FontSet,
    krilla_fonts: &mut KrillaFonts,
) {
    for line in &block.lines {
        for segment in &line.segments {
            draw_segment(surface, segment, line.baseline, fonts, krilla_fonts);
        }
    }
}

fn draw_segment(
    surface: &mut Surface,
    segment: &TextSegment,
    baseline: f32,
    fonts: &FontSet,
    krilla_fonts: &mut KrillaFonts,
) {
    let style = &segment.style;
    // Superscript and subscript runs sit above or below the line's baseline.
    let baseline = baseline - style.rise;
    let Some(font) = krilla_fonts.get(style) else {
        return;
    };
    let face = fonts.face(style);
    let glyphs: Vec<KrillaGlyph> = segment
        .text
        .char_indices()
        .map(|(at, ch)| {
            let glyph = face.glyph(ch).unwrap_or(NOTDEF);
            KrillaGlyph::new(
                GlyphId::new(u32::from(glyph)),
                face.advance(glyph),
                0.0,
                0.0,
                0.0,
                at..at + ch.len_utf8(),
                None,
            )
        })
        .collect();
    surface.set_fill(Some(fill(style.color)));
    surface.set_stroke(None);
    // Narrow fonts: squeeze the glyphs horizontally around the segment's start.
    let squeezed = (style.width - 1.0).abs() > f32::EPSILON;
    if squeezed {
        let shift = segment.x * (1.0 - style.width);
        surface.push_transform(&Transform::from_row(style.width, 0.0, 0.0, 1.0, shift, 0.0));
    }
    surface.draw_glyphs(
        Point::from_xy(segment.x, baseline),
        &glyphs,
        font,
        &segment.text,
        style.size,
        false,
    );
    if squeezed {
        surface.pop();
    }
    let thickness = (style.size * BAR_THICKNESS).max(0.5);
    if style.underline {
        bar(
            surface,
            segment,
            baseline + style.size * UNDERLINE_OFFSET,
            thickness,
        );
    }
    if style.strike_through {
        bar(surface, segment, baseline - style.size * STRIKE_HEIGHT, thickness);
    }
}

/// A horizontal bar under or through the segment, in the current fill.
fn bar(surface: &mut Surface, segment: &TextSegment, y: f32, thickness: f32) {
    let width = segment.text.trim_end().chars().count();
    if width == 0 || segment.width <= 0.0 {
        return;
    }
    let mut path = PathBuilder::new();
    if let Some(rect) = Rect::from_xywh(segment.x, y, segment.width, thickness) {
        path.push_rect(rect);
    }
    if let Some(path) = path.finish() {
        surface.draw_path(&path);
    }
}

/// An opaque fill in `color`.
#[must_use]
pub fn fill(color: Rgb) -> Fill {
    Fill {
        paint: krilla::color::rgb::Color::new(color.red, color.green, color.blue).into(),
        opacity: NormalizedF32::ONE,
        rule: krilla::paint::FillRule::default(),
    }
}
