//! Turns broken lines into positioned [`TextLine`]s; lays text out inside a fixed box.

use super::line_break::{break_paragraph, BrokenLine};
use super::TextMeasure;
use crate::model::{Rect, TextBlock, TextLine, TextSegment};
use crate::style::Paragraph;

/// Positions `line` with its top at `top` and its block's left edge at `left`.
#[must_use]
pub fn to_text_line(line: &BrokenLine, left: f32, top: f32) -> TextLine {
    TextLine {
        baseline: top + line.ascent,
        segments: line
            .segments
            .iter()
            .map(|s| TextSegment {
                x: left + s.x,
                ..s.clone()
            })
            .collect(),
    }
}

/// Lays paragraphs out inside `rect` (a text box, header, footer or cell). Lines that do not
/// fit below the box are dropped, the way a frame clips its overflow.
#[must_use]
pub fn lay_out_block(rect: Rect, paragraphs: &[Paragraph], measure: &dyn TextMeasure) -> TextBlock {
    const EPSILON: f32 = 0.01;
    let mut lines = Vec::new();
    let mut y = rect.y;
    'paragraphs: for paragraph in paragraphs {
        if y > rect.y {
            y += paragraph.format.space_before;
        }
        for line in break_paragraph(paragraph, rect.width, measure) {
            if y + line.height() > rect.bottom() + EPSILON {
                break 'paragraphs;
            }
            lines.push(to_text_line(&line, rect.x, y));
            y += line.height();
        }
        y += paragraph.format.space_after;
    }
    TextBlock { rect, lines }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::style::{StyledText, TextStyle};

    #[test]
    fn clips_lines_below_the_box() {
        let paragraph = |text: &str| Paragraph {
            runs: vec![StyledText {
                text: text.into(),
                style: TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            }],
            ..Paragraph::default()
        };
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 50.0,
            height: 25.0,
        };
        let block = lay_out_block(
            rect,
            &[paragraph("one"), paragraph("two"), paragraph("three")],
            &HalfEm,
        );
        assert_eq!(block.lines.len(), 2);
        assert!((block.lines[0].baseline - 28.0).abs() < 0.001);
        assert!((block.lines[1].segments[0].x - 10.0).abs() < 0.001);
    }
}
