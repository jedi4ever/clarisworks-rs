//! Text wrap around page objects (ClarisWorks "Text Wrap", ADR 0061): a line that meets the
//! keep-out box of an object with wrap set (its bounds grown by its gutter,
//! `build::wrap_objects`) is cut into the free stretches left and right of the boxes, and the
//! paragraph's words fill them left to right on one baseline, as AppleWorks prints it (public
//! "Press Release": words left of a spreadsheet frame, then more right of it). A stretch takes
//! whole words only; the paragraph's indents bound the line before the boxes cut it, so the
//! first-line indent shortens only the stretch it falls in. An irregular wrap keeps text out
//! of the object's outline, passed as slices [`OUTLINE_SLICE`] tall (ADR 0064).

use super::line_break::{BrokenLine, LineBreaker};
use crate::model::Rect;

/// The height of the keep-out slices an irregular wrap's outline comes as
/// (`build::wrap_outline`); a line beside them that no stretch takes moves down a whole line.
pub const OUTLINE_SLICE: f32 = 0.5;

/// The free stretches (left and right edge) of `[left, right]` for a line from `top` to
/// `top + height` around the keep-out boxes `obstacles`; `None` when no box meets the line.
#[must_use]
pub fn free_stretches(
    obstacles: &[Rect],
    top: f32,
    height: f32,
    left: f32,
    right: f32,
) -> Option<Vec<(f32, f32)>> {
    let mut blocked: Vec<(f32, f32)> = obstacles
        .iter()
        .filter(|o| o.y < top + height && o.bottom() > top && o.x < right && o.right() > left)
        .map(|o| (o.x, o.right()))
        .collect();
    if blocked.is_empty() {
        return None;
    }
    blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut free = Vec::new();
    let mut x = left;
    for (from, to) in blocked {
        if from > x {
            free.push((x, from));
        }
        x = x.max(to);
    }
    if right > x {
        free.push((x, right));
    }
    Some(free)
}

/// The next line of `breaker` at `top` in the block `[left, left + width]` around the
/// keep-out boxes `obstacles` (segment `x` relative to `left`), and where the next starts.
///
/// # Errors
///
/// The height to try again from, when no free stretch beside the boxes takes a word.
pub fn fit_line(
    breaker: &LineBreaker,
    obstacles: &[Rect],
    top: f32,
    left: f32,
    width: f32,
) -> Result<(BrokenLine, usize), f32> {
    let whole = breaker.peek(width);
    if obstacles.is_empty() || breaker.at_end() {
        return Ok(whole); // an empty line keeps its place beside an object
    }
    let mut height = whole.0.height();
    // The line's height decides what it meets; settle in a few rounds.
    for _ in 0..4 {
        let Some(stretches) = free_stretches(obstacles, top, height, left, left + width) else {
            return Ok(breaker.peek(width));
        };
        let Some((line, next)) = fill_stretches(breaker, &stretches, left, width) else {
            return Err(below(obstacles, top, height));
        };
        if (line.height() - height).abs() < 0.01 {
            return Ok((line, next));
        }
        height = line.height();
    }
    let stretches = free_stretches(obstacles, top, height, left, left + width).unwrap_or_default();
    fill_stretches(breaker, &stretches, left, width).ok_or_else(|| below(obstacles, top, height))
}

/// Fills `stretches` (absolute edges) with whole words, left to right, within the paragraph's
/// indents: one line of all the pieces, or `None` when no stretch takes a word.
fn fill_stretches(
    breaker: &LineBreaker,
    stretches: &[(f32, f32)],
    left: f32,
    width: f32,
) -> Option<(BrokenLine, usize)> {
    let (low, high) = breaker.line_bounds(width);
    let mut at = breaker.start;
    let mut line: Option<BrokenLine> = None;
    for &(from, to) in stretches {
        let (from, to) = ((from - left).max(low), (to - left).min(high));
        if to - from < 1.0 || breaker.done_at(at) {
            continue;
        }
        let (piece, next) = breaker.line_at(at, from, to - from, true);
        if next == at {
            continue; // not even one word fits here
        }
        at = next;
        line = Some(match line {
            None => piece,
            Some(mut joined) => {
                joined.ascent = joined.ascent.max(piece.ascent);
                joined.below = joined.below.max(piece.below);
                joined.segments.extend(piece.segments);
                joined
            }
        });
        if breaker.soft_break_before(at) {
            break; // a line break ends the line here
        }
    }
    line.map(|line| (line, at))
}

impl LineBreaker<'_> {
    /// Whether nothing is left but the paragraph's empty last line (or nothing at all).
    fn at_end(&self) -> bool {
        self.done_at(self.start)
    }

    /// Whether every character is placed from `at` on.
    fn done_at(&self, at: usize) -> bool {
        at >= self.chars.len()
    }

    /// Whether the character before `at` is a soft line break.
    fn soft_break_before(&self, at: usize) -> bool {
        at > 0 && self.chars.get(at - 1).is_some_and(|&(c, _)| c == '\n')
    }

    /// The next line's left and right edge from the block's left edge after the paragraph's
    /// indents (the first-line indent on the first line), in a block `width` wide.
    fn line_bounds(&self, width: f32) -> (f32, f32) {
        let format = &self.paragraph.format;
        let first = if self.lines == 0 {
            format.first_line_indent
        } else {
            0.0
        };
        (format.left_indent + first, width - format.right_indent)
    }
}

/// The lowest bottom of the boxes that meet the line, at least a point below `top`; beside
/// an irregular wrap's outline slices, one line down (AppleWorks keeps its line grid there).
fn below(obstacles: &[Rect], top: f32, height: f32) -> f32 {
    let meeting = obstacles
        .iter()
        .filter(|o| o.y < top + height && o.bottom() > top);
    if meeting.clone().any(|o| o.height <= OUTLINE_SLICE + 0.001) {
        return top + height.max(1.0);
    }
    meeting
        .map(Rect::bottom)
        .fold(f32::INFINITY, f32::min)
        .max(top + 1.0)
}

#[cfg(test)]
#[path = "wrap_test.rs"]
mod tests;
