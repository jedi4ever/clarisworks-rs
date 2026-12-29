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
    let metrics = measure.metrics(&text.style);
    let rise = text.style.rise;
    LineMetrics {
        ascent: metrics.ascent + rise.max(0.0),
        descent: metrics.descent + (-rise).max(0.0),
        ..metrics
    }
}
