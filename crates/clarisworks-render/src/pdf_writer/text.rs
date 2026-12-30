//! Text segments as PDF glyph runs, with underline (single or double) and strike-through
//! bars, letter spacing, and hollow (outline) or shadowed letters.

use super::KrillaFonts;
use crate::fonts::{FontFace, FontSet, NOTDEF};
use crate::model::{TextBlock, TextSegment};
use crate::style::Rgb;
use krilla::geom::{PathBuilder, Point, Rect, Transform};
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{GlyphId, KrillaGlyph};

/// Underline offset below the baseline and bar thickness, in ems (typical Mac values).
const UNDERLINE_OFFSET: f32 = 0.12;
const BAR_THICKNESS: f32 = 0.05;
/// Strike-through height above the baseline, in ems.
const STRIKE_HEIGHT: f32 = 0.3;
/// Pen of hollow letters and the shadow's offset, in ems (QuickDraw: one pixel at 12 pt,
/// i.e. about 1/12 em for the shadow and a thinner pen for a crisp outline).
const OUTLINE_WIDTH: f32 = 0.04;
const SHADOW_OFFSET: f32 = 0.08;

/// Draws every line of `block`.
pub fn draw_text_block(
    surface: &mut Surface,
    block: &TextBlock,
    fonts: &FontSet,
    krilla_fonts: &mut KrillaFonts,
) {
    if let Some(rotation) = &block.rotation {
        surface.push_transform(&super::pattern::rotation_transform(rotation));
    }
    for line in &block.lines {
        for segment in &line.segments {
            draw_segment(surface, segment, line.baseline, fonts, krilla_fonts);
        }
    }
    if block.rotation.is_some() {
        surface.pop();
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
    let glyphs = run_glyphs(segment, face);
    // Narrow fonts: squeeze the glyphs horizontally around the segment's start.
    let squeezed = (style.width - 1.0).abs() > f32::EPSILON;
    if squeezed {
        let shift = segment.x * (1.0 - style.width);
        surface.push_transform(&Transform::from_row(style.width, 0.0, 0.0, 1.0, shift, 0.0));
    }
    let draw = |surface: &mut Surface, dx: f32, dy: f32| {
        surface.draw_glyphs(
            Point::from_xy(segment.x + dx, baseline + dy),
            &glyphs,
            font.clone(),
            &segment.text,
            style.size,
            false,
        );
    };
    let hollow = style.outline || style.shadow;
    if style.shadow {
        // QuickDraw's shadow: the letters again, filled, down and to the right.
        let offset = (style.size * SHADOW_OFFSET).max(1.0);
        surface.set_fill(Some(fill(style.color)));
        surface.set_stroke(None);
        draw(surface, offset, offset);
    }
    if hollow {
        // Hollow letters: an outline in the text colour around a white inside (which also
        // hides the shadow behind them).
        surface.set_fill(style.shadow.then(|| fill(Rgb::WHITE)));
        surface.set_stroke(Some(outline_stroke(style.color, style.size)));
    } else {
        surface.set_fill(Some(fill(style.color)));
        surface.set_stroke(None);
    }
    draw(surface, 0.0, 0.0);
    surface.set_stroke(None);
    surface.set_fill(Some(fill(style.color)));
    if squeezed {
        surface.pop();
    }
    let thickness = (style.size * BAR_THICKNESS).max(0.5);
    if style.underline {
        let under = baseline + style.size * UNDERLINE_OFFSET;
        bar(surface, segment, under, thickness);
        if style.double_underline {
            bar(surface, segment, under + 2.0 * thickness, thickness);
        }
    }
    if style.strike_through {
        bar(surface, segment, baseline - style.size * STRIKE_HEIGHT, thickness);
    }
}

/// The segment's glyphs, spread evenly to the width layout gave it (whole-point QuickDraw
/// advances, ADR 0040), as the printer driver's `ashow` spreads AppleWorks's runs: each glyph keeps
/// its own outline width plus an equal share of the difference.
fn run_glyphs(segment: &TextSegment, face: &FontFace) -> Vec<KrillaGlyph> {
    let style = &segment.style;
    let em = (style.size * style.width).max(f32::EPSILON);
    // Letter spacing in ems of the drawn (possibly squeezed) glyphs.
    let spacing = style.letter_spacing / em;
    let ids: Vec<u16> = segment
        .text
        .chars()
        .map(|ch| face.glyph(ch).unwrap_or(NOTDEF))
        .collect();
    let natural: f32 = ids.iter().map(|&g| face.advance(g) + spacing).sum();
    #[allow(clippy::cast_precision_loss)] // a segment holds far fewer than 2^24 glyphs
    let count = ids.len().max(1) as f32;
    let extra = if segment.width > 0.0 {
        (segment.width / em - natural) / count
    } else {
        0.0
    };
    segment
        .text
        .char_indices()
        .zip(ids)
        .map(|((at, ch), glyph)| {
            KrillaGlyph::new(
                GlyphId::new(u32::from(glyph)),
                face.advance(glyph) + spacing + extra,
                0.0,
                0.0,
                0.0,
                at..at + ch.len_utf8(),
                None,
            )
        })
        .collect()
}

/// The pen of hollow (outline, shadow) letters: a hairline that grows with the size.
fn outline_stroke(color: Rgb, size: f32) -> Stroke {
    Stroke {
        paint: krilla::color::rgb::Color::new(color.red, color.green, color.blue).into(),
        width: (size * OUTLINE_WIDTH).max(0.4),
        opacity: NormalizedF32::ONE,
        ..Stroke::default()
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
