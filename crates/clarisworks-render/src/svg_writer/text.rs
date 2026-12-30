//! Text blocks as SVG `<text>`, drawn as the PDF writer draws them: one element per segment
//! at its baseline, glyphs spread to the laid-out width (`letter-spacing`, ADR 0049), narrow
//! fonts squeezed from the segment's start, hollow and shadowed letters, and underline and
//! strike-through bars as rectangles at the PDF writer's offsets.

use crate::html_writer::escape::{escape, num};
use crate::html_writer::svg_pattern::rotation_attribute;
use crate::html_writer::text::hex_color;
use crate::model::{TextBlock, TextSegment};
use crate::pdf_writer::text::{BAR_THICKNESS, OUTLINE_WIDTH, SHADOW_OFFSET, STRIKE_HEIGHT, UNDERLINE_OFFSET};
use crate::style::{FontFamily, Rgb, TextStyle};
use std::fmt::Write;

/// Writes every segment of `block`, inside a turned group when the block is rotated.
pub fn write_block(out: &mut String, block: &TextBlock) {
    let turned = block.rotation.is_some();
    if turned {
        let _ = write!(out, "<g{}>", rotation_attribute(block.rotation.as_ref()));
    }
    for line in &block.lines {
        for segment in &line.segments {
            write_segment(out, segment, line.baseline);
        }
    }
    if turned {
        out.push_str("</g>");
    }
}

/// The font stack of a family, as in the HTML writer (the PDF's Liberation face first).
fn font_family(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Serif => "'Liberation Serif', 'Times New Roman', Tinos, Times, serif",
        FontFamily::Sans => "'Liberation Sans', Arial, Arimo, Helvetica, sans-serif",
        FontFamily::Mono => "'Liberation Mono', 'Courier New', Cousine, Courier, monospace",
    }
}

fn write_segment(out: &mut String, segment: &TextSegment, baseline: f32) {
    let text = escape(&segment.text);
    if text.is_empty() {
        return;
    }
    let style = &segment.style;
    let baseline = baseline - style.rise;
    if style.shadow {
        let offset = (style.size * SHADOW_OFFSET).max(1.0);
        let fill = format!(" fill=\"{}\"", hex_color(style.color));
        glyphs(out, segment, &text, (offset, baseline + offset), &fill);
    }
    let paint = if style.outline || style.shadow {
        let inside = if style.shadow { "#ffffff" } else { "none" };
        format!(
            " fill=\"{inside}\" stroke=\"{}\" stroke-width=\"{}\"",
            hex_color(style.color),
            num((style.size * OUTLINE_WIDTH).max(0.4))
        )
    } else if style.color == Rgb::BLACK {
        String::new()
    } else {
        format!(" fill=\"{}\"", hex_color(style.color))
    };
    glyphs(out, segment, &text, (0.0, baseline), &paint);
    bars(out, segment, baseline);
}

/// One `<text>` of the segment's glyphs moved right by `dx`, on baseline `y`.
fn glyphs(out: &mut String, segment: &TextSegment, text: &str, (dx, y): (f32, f32), paint: &str) {
    let style = &segment.style;
    let size = if style.size.is_finite() && style.size > 0.0 {
        style.size
    } else {
        12.0
    };
    let x = segment.x + dx;
    let _ = write!(
        out,
        "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\"{}{}{paint}",
        num(x),
        num(y),
        font_family(style.family),
        num(size),
        if style.bold { " font-weight=\"bold\"" } else { "" },
        if style.italic {
            " font-style=\"italic\""
        } else {
            ""
        },
    );
    let squeeze = squeeze(style);
    let spacing = crate::text_spread::shared_fonts().map_or(style.letter_spacing, |fonts| {
        crate::text_spread::spread_per_glyph(segment, fonts)
    }) / squeeze;
    if spacing.abs() >= 0.005 && spacing.is_finite() {
        let _ = write!(out, " letter-spacing=\"{}\"", num(spacing));
    }
    if (squeeze - 1.0).abs() > f32::EPSILON {
        // Squeezed from the segment's start (the shadow with it), as the PDF does.
        let _ = write!(
            out,
            " transform=\"matrix({} 0 0 1 {} 0)\"",
            num(squeeze),
            num(segment.x * (1.0 - squeeze))
        );
    }
    let _ = write!(out, " xml:space=\"preserve\">{text}</text>");
}

fn squeeze(style: &TextStyle) -> f32 {
    if style.width.is_finite() && style.width > 0.0 {
        style.width
    } else {
        1.0
    }
}

/// Underline (single or double) and strike-through bars, where the PDF draws them.
fn bars(out: &mut String, segment: &TextSegment, baseline: f32) {
    let style = &segment.style;
    if segment.text.trim_end().is_empty() || segment.width <= 0.0 {
        return;
    }
    let thickness = (style.size * BAR_THICKNESS).max(0.5);
    let mut at = Vec::new();
    if style.underline {
        let under = baseline + style.size * UNDERLINE_OFFSET;
        at.push(under);
        if style.double_underline {
            at.push(under + 2.0 * thickness);
        }
    }
    if style.strike_through {
        at.push(baseline - style.size * STRIKE_HEIGHT);
    }
    for y in at {
        let _ = write!(
            out,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
            num(segment.x),
            num(y),
            num(segment.width),
            num(thickness),
            hex_color(style.color)
        );
    }
}
