//! Text segments as absolutely placed `<span>`s: real text, selectable and searchable.
//!
//! The layout model gives each segment's baseline; CSS has no "place by baseline", so each
//! span gets `line-height: 0` and an empty `::after` inline block `1em` tall whose bottom sits
//! on the baseline. The line box then starts exactly `1em` (the font size) above the
//! baseline, so `top = baseline - size` puts the baseline where the model says, whatever font
//! the browser picks.

use super::escape::{escape, num};
use crate::model::{TextBlock, TextSegment};
use crate::style::{FontFamily, Rgb};
use std::fmt::Write;

/// Writes every line of `block` inside a `<div class="tb">` (the block is not positioned:
/// spans are placed relative to the page).
pub fn write_text_block(out: &mut String, block: &TextBlock, class: &str) {
    let _ = write!(out, "<div class=\"{class}\">");
    for line in &block.lines {
        for segment in &line.segments {
            write_segment(out, segment, line.baseline);
        }
    }
    out.push_str("</div>");
}

/// One segment as a `<span class="t ...">`; segments without text are left out.
pub fn write_segment(out: &mut String, segment: &TextSegment, baseline: f32) {
    let text = escape(&segment.text);
    if text.is_empty() {
        return;
    }
    let style = &segment.style;
    let size = if style.size.is_finite() && style.size > 0.0 {
        style.size
    } else {
        12.0
    };
    let mut classes = String::from(family_class(style.family));
    if style.bold {
        classes.push_str(" b");
    }
    if style.italic {
        classes.push_str(" i");
    }
    let _ = write!(
        out,
        "<span class=\"t {classes}\" style=\"left:{}pt;top:{}pt;font-size:{}pt",
        num(segment.x),
        num(baseline - style.rise - size),
        num(size)
    );
    if style.color != Rgb::BLACK {
        let _ = write!(out, ";color:{}", hex_color(style.color));
    }
    match (style.underline, style.strike_through) {
        (true, true) => out.push_str(";text-decoration:underline line-through"),
        (true, false) => out.push_str(";text-decoration:underline"),
        (false, true) => out.push_str(";text-decoration:line-through"),
        (false, false) => {}
    }
    // Narrow fonts: squeeze horizontally from the segment's left edge, as the PDF does.
    if (style.width - 1.0).abs() > f32::EPSILON && style.width.is_finite() && style.width > 0.0 {
        let _ = write!(
            out,
            ";transform:scaleX({});transform-origin:0 0",
            num(style.width)
        );
    }
    let _ = write!(out, "\">{text}</span>");
}

/// The CSS class holding the font stack of a family (see `STYLE` in `mod.rs`).
#[must_use]
pub fn family_class(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Serif => "serif",
        FontFamily::Sans => "sans",
        FontFamily::Mono => "mono",
    }
}

/// `#rrggbb`.
#[must_use]
pub fn hex_color(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
}

#[cfg(test)]
#[path = "text_test.rs"]
mod tests;
