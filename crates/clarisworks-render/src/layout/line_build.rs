//! One broken line's segments, height and alignment.

use super::line_break::BrokenLine;
use super::run_measure::{run_advance, run_metrics};
use super::tabs::{next_tab, tab_x};
use super::{LineMetrics, TextMeasure};
use crate::model::TextSegment;
use crate::style::{Alignment, Paragraph, TextStyle};

/// Groups the line's characters into segments (a new one per style change and after a tab).
/// The line is as tall as its tallest run, counting the spaces it broke at (`tail`) and, on a
/// paragraph's last line, the paragraph mark's style (`mark`), as AppleWorks measures them.
pub fn build_line(
    paragraph: &Paragraph,
    chars: &[(char, usize)],
    tail: &[(char, usize)],
    mark: Option<&TextStyle>,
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
            let to = tab_x(paragraph, &chars[i + 1..], x, measure);
            if let Some(leader) = next_tab(&paragraph.format, x).leader {
                segments.extend(leader_segment(leader, &paragraph.runs[run].style, x, to, measure));
            }
            x = to;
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
                field: paragraph.runs[run].field,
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
    let mut tail_runs: Vec<usize> = tail.iter().map(|&(_, run)| run).collect();
    tail_runs.dedup();
    metrics.extend(
        tail_runs
            .into_iter()
            .map(|run| run_metrics(paragraph, run, measure)),
    );
    metrics.extend(mark.map(|style| measure.metrics(style)));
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

/// The leader characters that fit between `from` and `to`, ending at `to`.
fn leader_segment(
    leader: char,
    style: &TextStyle,
    from: f32,
    to: f32,
    measure: &dyn TextMeasure,
) -> Option<TextSegment> {
    let advance = measure.advance(style, leader);
    if advance <= 0.0 || to - from < advance {
        return None;
    }
    // Whole characters only; the count is bounded by the line width over a glyph's.
    let whole = ((to - from) / advance + 0.01).floor();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = whole as usize;
    let width = advance * whole;
    Some(TextSegment {
        x: to - width,
        width,
        text: leader.to_string().repeat(count),
        style: *style,
        inline: None,
        field: None,
    })
}

/// An empty paragraph (or one holding only tabs) takes its height from its own style.
fn empty_style(paragraph: &Paragraph) -> TextStyle {
    paragraph
        .runs
        .first()
        .map_or(paragraph.empty_style, |run| run.style)
}

pub fn align(line: &mut BrokenLine, alignment: Alignment, available: f32) {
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
