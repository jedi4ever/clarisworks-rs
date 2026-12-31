//! Greedy line breaking of one paragraph into lines of a given width.
//!
//! Lines break after a space (spaces hang past the right edge), after a hyphen inside a word,
//! at a soft line break (`\n`), or inside a word that is wider than the whole line. Tabs jump
//! to the next stop (left, right, centre or decimal aligned, `tabs`); justified lines stretch
//! (`justify`).

use super::justify::justify;
use super::line_build::{align, build_line};
use super::run_measure::run_advance;
use super::tabs::tab_x;
use super::TextMeasure;
use crate::model::TextSegment;
use crate::style::{Alignment, Paragraph};

/// The narrowest line left after indents (points; a quarter of narrower blocks), so a
/// corrupt indent cannot squeeze a paragraph to one character per line.
const MIN_ROOM: f32 = 36.0;

/// One broken line; segment `x` is relative to the block's left edge.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokenLine {
    /// The styled segments on the line, left to right.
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
    let mut breaker = LineBreaker::new(paragraph, measure);
    let mut lines = Vec::new();
    while !breaker.is_done() {
        let (line, next) = breaker.peek(width);
        breaker.commit(next);
        lines.push(line);
    }
    lines
}

/// Breaks a paragraph one line at a time, each line for its own width (text wrapping
/// around objects gives lines different room).
pub struct LineBreaker<'a> {
    pub(super) paragraph: &'a Paragraph,
    measure: &'a dyn TextMeasure,
    pub(super) chars: Vec<(char, usize)>,
    pub(super) start: usize,
    pub(super) lines: usize,
}

impl<'a> LineBreaker<'a> {
    /// Starts at the paragraph's first character.
    #[must_use]
    pub fn new(paragraph: &'a Paragraph, measure: &'a dyn TextMeasure) -> Self {
        let chars = paragraph
            .runs
            .iter()
            .enumerate()
            .flat_map(|(index, run)| run.text.chars().map(move |c| (c, index)))
            .collect();
        LineBreaker {
            paragraph,
            measure,
            chars,
            start: 0,
            lines: 0,
        }
    }

    /// Whether every line is out (an empty paragraph still has one).
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.lines > 0 && self.start >= self.chars.len()
    }

    /// The next line in a block `width` wide, and where the line after it starts (pass it
    /// to [`Self::commit`] to keep the line).
    #[must_use]
    pub fn peek(&self, width: f32) -> (BrokenLine, usize) {
        let format = &self.paragraph.format;
        let first = if self.lines == 0 {
            format.first_line_indent
        } else {
            0.0
        };
        let wanted = format.left_indent + first;
        let room = (width / 4.0).min(MIN_ROOM);
        let indent = wanted.min((width - room - format.right_indent).max(0.0));
        let available = (width - format.right_indent - indent).max(room);
        self.line_at(self.start, indent, available, false)
    }

    /// The line from character `start` on, `indent` from the block's left edge and `available`
    /// wide, and where the next starts; with `whole_words`, an empty line (next = `start`)
    /// when the first word does not fit, instead of one broken inside the word.
    pub(super) fn line_at(
        &self,
        start: usize,
        indent: f32,
        available: f32,
        whole_words: bool,
    ) -> (BrokenLine, usize) {
        let (paragraph, measure, chars) = (self.paragraph, self.measure, &self.chars);
        let format = &paragraph.format;
        let (end, next) = find_break(paragraph, &chars[start..], indent, available, measure);
        let skip = whole_words && end == next && !fits_whole(&chars[start..], end);
        let (end, next) = if skip { (0, 0) } else { (end, next) };
        let ends_paragraph = start + next >= chars.len();
        let mark = paragraph.mark_style.as_ref().filter(|_| ends_paragraph);
        let tail = &chars[start + end..(start + next).max(start + end)];
        let mut line = build_line(paragraph, &chars[start..start + end], tail, mark, indent, measure);
        let last = (start + next >= chars.len() && !paragraph.stored.continues) || next > end;
        if format.alignment == Alignment::Justify && !last {
            justify(&mut line, available, measure);
        }
        align(&mut line, format.alignment, available);
        (line, start + next)
    }

    /// Keeps the line [`Self::peek`] returned `next` for.
    pub fn commit(&mut self, next: usize) {
        self.start = next.min(self.chars.len());
        self.lines += 1;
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
        if c == ' ' || object || hyphen_inside_word(chars, i) {
            last_break = Some(i + 1);
        }
    }
    (chars.len(), chars.len())
}

/// Whether a line of `chars` cut after `end` characters ends at a word's end: the text's end,
/// or a space, hyphen or inline object before the cut, or a space after it.
fn fits_whole(chars: &[(char, usize)], end: usize) -> bool {
    end == chars.len()
        || (end > 0 && matches!(chars[end - 1].0, ' ' | '-' | '\u{fffc}'))
        || matches!(chars[end].0, ' ' | '\u{fffc}')
}

/// A hyphen with a non-space before and a letter or digit after: AppleWorks may break the line
/// after it (emulator prints, `docs/learnings/print-comparison.md`).
fn hyphen_inside_word(chars: &[(char, usize)], i: usize) -> bool {
    chars[i].0 == '-'
        && i > 0
        && !chars[i - 1].0.is_whitespace()
        && chars.get(i + 1).is_some_and(|(c, _)| c.is_alphanumeric())
}

#[cfg(test)]
#[path = "line_break_test.rs"]
mod tests;

#[cfg(test)]
#[path = "line_format_test.rs"]
mod format_tests;
