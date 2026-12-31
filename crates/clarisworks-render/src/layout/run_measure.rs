//! Width and height of one run for line breaking: an inline object (a character-anchored
//! picture or group, `crate::inline_object`) is one box of its size standing on the
//! baseline; other runs are measured glyph by glyph.

use super::{LineMetrics, TextMeasure};
use crate::style::Paragraph;

/// Advance of `c` in run `run`: an inline object's width, else the glyph's.
pub fn run_advance(paragraph: &Paragraph, run: usize, c: char, measure: &dyn TextMeasure) -> f32 {
    let text = &paragraph.runs[run];
    match &text.inline {
        Some(object) => object.width,
        None => measure.advance(&text.style, c),
    }
}

/// Metrics of run `run`: an inline object stands on the baseline, as tall as it is; a
/// raised run reaches higher, a lowered one deeper, by its shift.
pub fn run_metrics(paragraph: &Paragraph, run: usize, measure: &dyn TextMeasure) -> LineMetrics {
    let text = &paragraph.runs[run];
    if let Some(object) = &text.inline {
        return LineMetrics {
            ascent: object.height,
            descent: 0.0,
            leading: 0.0,
        };
    }
    style_metrics(&text.style, measure)
}

/// Metrics of text in `style`: a raised (superscript) run makes the line taller above by its
/// shift plus a point, a lowered (subscript) one deeper below (AppleWorks 6, Helvetica 9-36,
/// `tools/emulator/inline_specs.py`: 10 points, shift 2, line 3 points taller; 36, shift 7,
/// 8 points), an empty raised paragraph too (public "Press Release": the empty superscript
/// line above the title; ADR 0061). Underlined, outlined and shadowed text reaches further
/// (QuickDraw's style extras, ADR 0070): `face_extra`.
pub fn style_metrics(style: &crate::style::TextStyle, measure: &dyn TextMeasure) -> LineMetrics {
    let metrics = measure.metrics(style);
    let extra = |shift: f32| if shift > 0.0 { shift + 1.0 } else { 0.0 };
    let (above, below) = face_extra(style);
    LineMetrics {
        ascent: metrics.ascent + extra(style.rise) + above,
        descent: metrics.descent + extra(-style.rise) + below,
        ..metrics
    }
}

/// Points a line grows above and below its baseline for the run's face, as AppleWorks 6
/// prints it (synthetic documents in seven families at 9 to 24 points and the faces
/// together, `tools/emulator/underline_specs.py`): outline and shadow one above (one in all);
/// below, underline one, outline one and shadow two, added up (all three: four).
fn face_extra(style: &crate::style::TextStyle) -> (f32, f32) {
    let points = |on: bool, value: f32| if on { value } else { 0.0 };
    let above = points(style.outline || style.shadow, 1.0);
    let below = points(style.underline, 1.0) + points(style.outline, 1.0) + points(style.shadow, 2.0);
    (above, below)
}
