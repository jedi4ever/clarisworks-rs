//! Greedy line breaking of one paragraph into lines of a given width.
//!
//! Lines break after a space (spaces hang past the right edge), at a soft line break
//! (`\n`), or inside a word that is wider than the whole line. Tabs jump to the next stop
//! (left, right, centre or decimal aligned, `tabs`); justified lines stretch (`justify`).

use super::justify::justify;
use super::run_measure::{run_advance, run_metrics};
use super::tabs::tab_x;
use super::{LineMetrics, TextMeasure};
use crate::model::TextSegment;
use crate::style::{Alignment, Paragraph, TextStyle};

/// The narrowest line left after indents (points; a quarter of narrower blocks), so a
/// corrupt indent cannot squeeze a paragraph to one character per line.
const MIN_ROOM: f32 = 36.0;

/// One broken line; segment `x` is relative to the block's left edge.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokenLine {
    pub segments: Vec<TextSegment>,
    /// Width of the line's content without trailing spaces.
    pub content_width: f32,
    /// Tallest ascent on the line (points).
    pub ascent: f32,
    /// Deepest descent plus line gap, times the paragraph's line spacing.
    pub below: f32,
}

impl BrokenLine {
    /// Distance from this line's top to the next line's top.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.ascent + self.below
    }
}

/// Breaks `paragraph` into lines no wider than `width` (points).
#[must_use]
pub fn break_paragraph(paragraph: &Paragraph, width: f32, measure: &dyn TextMeasure) -> Vec<BrokenLine> {
    let chars: Vec<(char, usize)> = paragraph
        .runs
        .iter()
        .enumerate()
        .flat_map(|(index, run)| run.text.chars().map(move |c| (c, index)))
        .collect();
    let format = &paragraph.format;
    let mut lines = Vec::new();
    let mut start = 0;
    loop {
        let wanted = format.left_indent
            + if lines.is_empty() {
                format.first_line_indent
            } else {
                0.0
            };
        let room = (width / 4.0).min(MIN_ROOM);
        let indent = wanted.min((width - room - format.right_indent).max(0.0));
        let available = (width - format.right_indent - indent).max(room);
        let (end, next) = find_break(paragraph, &chars[start..], indent, available, measure);
        let mut line = build_line(paragraph, &chars[start..start + end], indent, measure);
        let last = start + next >= chars.len() || next > end;
        if format.alignment == Alignment::Justify && !last {
            justify(&mut line, available, measure);
        }
        align(&mut line, format.alignment, available);
        lines.push(line);
        start += next;
        if start >= chars.len() {
            return lines;
        }
    }
}

/// Returns (characters on this line, characters consumed including a soft break).
fn find_break(
    paragraph: &Paragraph,
    chars: &[(char, usize)],
    indent: f32,
    available: f32,
    measure: &dyn TextMeasure,
) -> (usize, usize) {
    let mut x = 0.0;
    let mut last_break = None;
    for (i, &(c, run)) in chars.iter().enumerate() {
        if c == '\n' {
            return (i, i + 1);
        }
        let advance = if c == '\t' {
            let position = indent + x;
            tab_x(paragraph, &chars[i + 1..], position, measure) - position
        } else {
            run_advance(paragraph, run, c, measure)
        };
        let object = paragraph.runs[run].inline.is_some();
        if object && i > 0 {
            last_break = Some(i);
        }
        if x + advance > available && c != ' ' && i > 0 {
            let at = last_break.unwrap_or(i);
            return (at, at);
        }
        x += advance;
        if c == ' ' || object {
            last_break = Some(i + 1);
        }
    }
    (chars.len(), chars.len())
}

/// Groups the line's characters into segments (a new one per style change and after a tab).
fn build_line(
    paragraph: &Paragraph,
    chars: &[(char, usize)],
    indent: f32,
    measure: &dyn TextMeasure,
) -> BrokenLine {
    let mut segments: Vec<TextSegment> = Vec::new();
    let mut x = indent;
    let mut content_right = indent;
    let mut open_run = None;
    let mut metrics: Vec<LineMetrics> = Vec::new();
    for (i, &(c, run)) in chars.iter().enumerate() {
        if c == '\t' {
            x = tab_x(paragraph, &chars[i + 1..], x, measure);
            open_run = None;
            continue;
        }
        let style = &paragraph.runs[run].style;
        if open_run != Some(run) {
            segments.push(TextSegment {
                x,
                width: 0.0,
                text: String::new(),
                style: *style,
                inline: paragraph.runs[run].inline.clone(),
            });
            metrics.push(run_metrics(paragraph, run, measure));
            open_run = Some(run);
        }
        let advance = run_advance(paragraph, run, c, measure);
        let segment = segments.last_mut().expect("a segment was just opened");
        segment.text.push(c);
        segment.width += advance;
        x += advance;
        if c != ' ' {
            content_right = x;
        }
    }
    if metrics.is_empty() {
        metrics.push(measure.metrics(&empty_style(paragraph)));
    }
    let ascent = metrics.iter().map(|m| m.ascent).fold(0.0, f32::max);
    let below = metrics.iter().map(|m| m.descent + m.leading).fold(0.0, f32::max);
    let spacing = paragraph.format.line_spacing.max(0.1);
    let below = match paragraph.format.line_height {
        Some(height) if height > 0.0 => height - ascent,
        _ => (ascent + below).mul_add(spacing, -ascent),
    };
    BrokenLine {
        segments,
        content_width: content_right - indent,
        ascent,
        below,
    }
}

/// An empty paragraph (or one holding only tabs) takes its height from its own style.
fn empty_style(paragraph: &Paragraph) -> TextStyle {
    paragraph
        .runs
        .first()
        .map_or(paragraph.empty_style, |run| run.style)
}

fn align(line: &mut BrokenLine, alignment: Alignment, available: f32) {
    let slack = (available - line.content_width).max(0.0);
    let shift = match alignment {
        Alignment::Left | Alignment::Justify => 0.0,
        Alignment::Center => slack / 2.0,
        Alignment::Right => slack,
    };
    for segment in &mut line.segments {
        segment.x += shift;
    }
}

#[cfg(test)]
#[path = "line_break_test.rs"]
mod tests;

#[cfg(test)]
#[path = "line_format_test.rs"]
mod format_tests;
