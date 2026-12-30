//! Text segments as absolutely placed `<span>`s: real text, selectable and searchable.
//!
//! The layout model gives each segment's baseline; CSS has no "place by baseline", so each
//! span gets `line-height: 0` and an empty `::after` inline block `1em` tall whose bottom sits
//! on the baseline. The line box then starts exactly `1em` (the font size) above the
//! baseline, so `top = baseline - size` puts the baseline where the model says, whatever font
//! the browser picks.

use super::escape::{escape, num};
use super::links::HtmlLinks;
use crate::model::{TextBlock, TextSegment};
use crate::pdf_writer::text::{BAR_THICKNESS, UNDERLINE_OFFSET};
use crate::style::{FontFamily, Rgb};
use std::fmt::Write;

/// Writes every line of `block` inside a `<div class="tb">` (the block is not positioned:
/// spans are placed relative to the page).
#[cfg(test)]
pub fn write_text_block(out: &mut String, block: &TextBlock, class: &str) {
    write_linked_block(out, block, class, None);
}

/// [`write_text_block`] with links and bookmark anchors from `links`.
pub fn write_linked_block(
    out: &mut String,
    block: &TextBlock,
    class: &str,
    mut links: Option<&mut HtmlLinks>,
) {
    match &block.rotation {
        // A turned block covers the page so its spans keep their page positions.
        Some(turn) => {
            let _ = write!(
                out,
                "<div class=\"{class}\" style=\"position:absolute;left:0;top:0;width:100%;height:100%;\
                 transform-origin:{}pt {}pt;transform:rotate({}deg)\">",
                num(turn.centre.0),
                num(turn.centre.1),
                num(-turn.degrees)
            );
        }
        None => {
            let _ = write!(out, "<div class=\"{class}\">");
        }
    }
    for line in &block.lines {
        for segment in &line.segments {
            write_linked_segment(out, segment, line.baseline, links.as_deref_mut());
        }
    }
    out.push_str("</div>");
}

/// One segment as a `<span class="t ...">`; segments without text are left out.
#[cfg(test)]
pub fn write_segment(out: &mut String, segment: &TextSegment, baseline: f32) {
    write_linked_segment(out, segment, baseline, None);
}

/// [`write_segment`], inside `<a href>` when it links somewhere and with its bookmark's
/// `id` the first time a bookmark shows.
pub fn write_linked_segment(
    out: &mut String,
    segment: &TextSegment,
    baseline: f32,
    links: Option<&mut HtmlLinks>,
) {
    let text = escape(&segment.text);
    let (href, id) = match links {
        Some(links) => (links.href(&segment.style), links.anchor_id(&segment.style)),
        None => (None, None),
    };
    // An empty segment is written only to hold a bookmark's id (an inline object's place).
    let href = href.filter(|_| !text.is_empty());
    if text.is_empty() && id.is_none() {
        return;
    }
    if let Some(href) = &href {
        let _ = write!(out, "<a href=\"{href}\" rel=\"noopener noreferrer\">");
    }
    let id = id.map(|id| format!(" id=\"{id}\"")).unwrap_or_default();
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
        "<span{id} class=\"t {classes}\" style=\"left:{}pt;top:{}pt;font-size:{}pt",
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
    if style.underline && style.double_underline {
        out.push_str(";text-decoration-style:double");
    }
    if style.underline || style.strike_through {
        // The PDF's bars, not the font's: its thickness, its underline position.
        let thickness = (size * BAR_THICKNESS).max(0.5);
        let offset = size * UNDERLINE_OFFSET;
        let _ = write!(
            out,
            ";text-decoration-thickness:{}pt;text-underline-offset:{}pt",
            num(thickness),
            num(offset)
        );
    }
    let spacing = letter_spacing(segment);
    if spacing.abs() >= 0.005 && spacing.is_finite() {
        let _ = write!(out, ";letter-spacing:{}pt", num(spacing));
    }
    if style.outline || style.shadow {
        // Hollow letters: a thin outline in the text colour, the inside see-through
        // (white over the shadow), as the PDF draws them.
        let colour = hex_color(style.color);
        let inside = if style.shadow { "#ffffff" } else { "transparent" };
        let pen = num((size * 0.04).max(0.4));
        let _ = write!(out, ";-webkit-text-stroke:{pen}pt {colour};color:{inside}");
        if style.shadow {
            let offset = num((size * 0.08).max(1.0));
            let _ = write!(out, ";text-shadow:{offset}pt {offset}pt {colour}");
        }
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
    if href.is_some() {
        out.push_str("</a>");
    }
}

/// The `letter-spacing` (points, before the `scaleX` squeeze) that makes the browser's
/// glyphs in the bundled faces, or metric-compatible ones, end where the PDF's end: the
/// shared spread of [`crate::text_spread`] (ADR 0049).
fn letter_spacing(segment: &TextSegment) -> f32 {
    let squeeze = segment.style.width;
    let squeeze = if squeeze.is_finite() && squeeze > 0.0 {
        squeeze
    } else {
        1.0
    };
    let share = crate::text_spread::shared_fonts().map_or(segment.style.letter_spacing, |fonts| {
        crate::text_spread::spread_per_glyph(segment, fonts)
    });
    share / squeeze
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
