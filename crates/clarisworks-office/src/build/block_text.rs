//! Laid-out text (a [`TextBlock`] of the renderer) as Word paragraphs that reproduce it line
//! for line: one paragraph per line with an exact line height (the distance to the next
//! baseline), the line's first segment at the left indent and every gap between segments as
//! a tab to a stop at the next segment's x. Word draws text on an exact line with its
//! descent on the line's bottom edge, so each line's box ends one descent below its baseline.
//! Each segment keeps our PDF's width through its letter spacing (`spread`), and the line may
//! run past the box's right edge (a negative right indent) instead of wrapping.

use super::spread::letter_spacing;
use crate::docx::model::{Para, Piece};
use clarisworks_render::internals::inline_object::OBJECT_CHARACTER;
use clarisworks_render::model::{TextBlock, TextLine};
use clarisworks_render::style::{Alignment, FontFamily, ParagraphFormat, TabAlignment, TabStop, TextStyle};

/// Gap between two segments (points) below which they are one piece of text.
const JOIN_GAP: f32 = 0.6;

/// How far (points) a line may run past the box's right edge before Word wraps it.
const OVERRUN: f32 = 36.0;

/// Descent of the bundled faces as a share of the size (Liberation fonts' hhea descent).
#[must_use]
pub fn descent(style: &TextStyle) -> f32 {
    let share = match style.family {
        FontFamily::Serif => 0.216,
        FontFamily::Sans => 0.212,
        FontFamily::Mono => 0.300,
    };
    style.size * share
}

/// The paragraphs of `block`: line `i`'s box runs from the previous line's bottom (the
/// block's top for the first) to one descent below its baseline.
#[must_use]
pub fn block_paragraphs(block: &TextBlock) -> Vec<Para> {
    let mut paragraphs = Vec::new();
    let mut bottom = block.rect.y;
    for line in block.lines.iter().filter(|l| !text_segments(l).is_empty()) {
        let style = line_style(line);
        let line_bottom = line.baseline + descent(&style);
        let mut height = line_bottom - bottom;
        if height < style.size * 0.5 {
            // Overprinted lines: Word cannot go back up, so the line keeps its own height.
            height = style.size * 1.15;
        }
        paragraphs.push(line_paragraph(line, block.rect.x, height));
        bottom += height;
    }
    paragraphs
}

/// The bottom of the block's last line (at least the block's own bottom).
#[must_use]
pub fn block_bottom(block: &TextBlock) -> f32 {
    block
        .lines
        .iter()
        .filter(|l| !text_segments(l).is_empty())
        .map(|line| line.baseline + descent(&line_style(line)))
        .fold(block.rect.bottom(), f32::max)
}

fn line_paragraph(line: &TextLine, left: f32, height: f32) -> Para {
    let segments = text_segments(line);
    let first_x = segments.first().map_or(left, |s| s.x);
    let mut format = ParagraphFormat {
        alignment: Alignment::Left,
        left_indent: (first_x - left).max(0.0),
        right_indent: -OVERRUN,
        line_height: Some(height.max(1.0)),
        ..ParagraphFormat::default()
    };
    let mut runs = Vec::new();
    let mut end = first_x;
    for (index, segment) in segments.iter().enumerate() {
        let mut text = segment.text.replace(OBJECT_CHARACTER, "");
        if index > 0 && segment.x - end > JOIN_GAP {
            format.tabs.push(TabStop {
                position: segment.x - left,
                alignment: TabAlignment::Left,
                decimal: '.',
                leader: None,
            });
            text.insert(0, '\t');
        }
        end = segment.x + segment.width;
        let style = TextStyle {
            letter_spacing: letter_spacing(segment),
            ..segment.style
        };
        runs.push(Piece::Text(text, style));
    }
    Para {
        format,
        runs,
        mark: Some(line_style(line)),
        ..Para::default()
    }
}

fn text_segments(line: &TextLine) -> Vec<&clarisworks_render::model::TextSegment> {
    line.segments
        .iter()
        .filter(|s| s.inline.is_none() && !s.text.chars().all(|c| c == OBJECT_CHARACTER))
        .collect()
}

fn line_style(line: &TextLine) -> TextStyle {
    text_segments(line)
        .into_iter()
        .max_by(|a, b| a.style.size.total_cmp(&b.style.size))
        .map_or_else(TextStyle::default, |s| s.style)
}

#[cfg(test)]
#[path = "block_text_test.rs"]
mod tests;
