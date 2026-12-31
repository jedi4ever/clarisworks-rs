//! Turns broken lines into positioned [`TextLine`]s; lays text out inside a fixed box.

use super::line_break::{BrokenLine, LineBreaker};
use super::wrap::fit_line;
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
    lay_out_block_around(rect, paragraphs, measure, &[])
}

/// Like [`lay_out_block`], with the lines wrapping around `obstacles` (the keep-out boxes of
/// page objects with text wrap, in the same coordinates as `rect`).
#[must_use]
pub fn lay_out_block_around(
    rect: Rect,
    paragraphs: &[Paragraph],
    measure: &dyn TextMeasure,
    obstacles: &[Rect],
) -> TextBlock {
    const EPSILON: f32 = 0.01;
    let mut lines = Vec::new();
    let mut y = rect.y;
    'paragraphs: for paragraph in paragraphs {
        if y > rect.y {
            y += paragraph.format.space_before;
        }
        let mut breaker = LineBreaker::new(paragraph, measure);
        while !breaker.is_done() {
            let (line, next) = match fit_line(&breaker, obstacles, y, rect.x, rect.width) {
                Ok(fitted) => fitted,
                Err(below) => {
                    y = below;
                    if y > rect.bottom() {
                        break 'paragraphs;
                    }
                    continue;
                }
            };
            if y + line.height() > rect.bottom() + EPSILON {
                break 'paragraphs;
            }
            breaker.commit(next);
            lines.push(to_text_line(&line, rect.x, y));
            y += line.height();
        }
        y += paragraph.format.space_after;
    }
    TextBlock {
        rect,
        lines,
        rotation: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::style::{StyledText, TextStyle};

    #[test]
    fn clips_lines_below_the_box() {
        let paragraph = |text: &str| Paragraph {
            runs: vec![StyledText::plain(
                text,
                TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            )],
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

    #[test]
    fn lines_wrap_around_an_object_in_the_box() {
        let paragraph = Paragraph {
            runs: vec![StyledText::plain(
                "aaaa bbbb cccc",
                TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            )],
            ..Paragraph::default()
        };
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        };
        // A keep-out box over the left half of the first 5 points: the first line goes
        // beside it, the next line below it is full width again.
        let object = Rect {
            x: 0.0,
            y: 0.0,
            width: 47.0,
            height: 5.0,
        };
        let block = lay_out_block_around(rect, &[paragraph.clone(), paragraph], &HalfEm, &[object]);
        let starts: Vec<(f32, &str)> = block
            .lines
            .iter()
            .map(|l| (l.segments[0].x, l.segments[0].text.as_str()))
            .collect();
        assert_eq!(
            starts,
            [(47.0, "aaaa bbbb "), (0.0, "cccc"), (0.0, "aaaa bbbb cccc")]
        );
    }

    #[test]
    fn lines_go_below_an_object_as_wide_as_the_box_and_stop_at_its_bottom() {
        let paragraph = Paragraph {
            runs: vec![StyledText::plain(
                "words",
                TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            )],
            ..Paragraph::default()
        };
        let rect = |height| Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height,
        };
        let banner = |height| Rect {
            width: 120.0,
            ..rect(height)
        };
        let block = lay_out_block_around(
            rect(100.0),
            std::slice::from_ref(&paragraph),
            &HalfEm,
            &[banner(30.0)],
        );
        let baselines: Vec<f32> = block.lines.iter().map(|l| l.baseline).collect();
        assert_eq!(baselines, [38.0], "the line starts below the banner (top 30)");
        // A banner over the whole box leaves no room: nothing is placed.
        let covered = lay_out_block_around(rect(100.0), &[paragraph], &HalfEm, &[banner(150.0)]);
        assert_eq!(covered.lines.len(), 0);
    }
}
