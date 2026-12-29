//! Text wrap around page objects (ClarisWorks "Text Wrap"): a line beside an object with
//! wrap set uses the widest free stretch of its block next to the object's bounding box
//! (an irregular wrap is approximated by the box too, ADR 0023).

use super::line_break::{BrokenLine, LineBreaker};
use crate::model::Rect;

/// Space kept free around a wrapped object, in points.
pub const WRAP_GUTTER: f32 = 3.0;
/// Narrowest stretch beside an object that still takes text, in points.
const MIN_WRAP_WIDTH: f32 = 36.0;

/// Where a line can go at one height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Span {
    /// The whole block width is free.
    Full,
    /// Only this stretch (left edge, width) is free.
    Part(f32, f32),
    /// Nothing wide enough: the line has to go below `y`.
    Blocked(f32),
}

/// The free stretch of `[left, left + width]` for a line from `top` to `top + height`.
#[must_use]
pub fn free_span(obstacles: &[Rect], top: f32, height: f32, left: f32, width: f32) -> Span {
    let right = left + width;
    let mut blocked: Vec<(f32, f32, f32)> = obstacles
        .iter()
        .map(|o| {
            (
                o.x - WRAP_GUTTER,
                o.x + o.width + WRAP_GUTTER,
                o.y + o.height + WRAP_GUTTER,
            )
        })
        .zip(obstacles)
        .filter(|&((from, to, _), o)| {
            o.y - WRAP_GUTTER < top + height
                && o.y + o.height + WRAP_GUTTER > top
                && from < right
                && to > left
        })
        .map(|(span, _)| span)
        .collect();
    if blocked.is_empty() {
        return Span::Full;
    }
    blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = (left, 0.0);
    let mut x = left;
    for &(from, to, _) in &blocked {
        if from - x > best.1 {
            best = (x, from - x);
        }
        x = x.max(to);
    }
    if right - x > best.1 {
        best = (x, right - x);
    }
    if best.1 >= MIN_WRAP_WIDTH.min(width) {
        Span::Part(best.0, best.1)
    } else {
        let below = blocked.iter().map(|b| b.2).fold(f32::INFINITY, f32::min);
        Span::Blocked(below.max(top + 1.0))
    }
}

/// The next line of `breaker` placed at `top` in the block `[left, left + width]`, around
/// `obstacles`: the line, where the next starts, and its left edge.
///
/// # Errors
///
/// The height below which to try again, when no stretch beside the objects is wide enough.
pub fn fit_line(
    breaker: &LineBreaker,
    obstacles: &[Rect],
    top: f32,
    left: f32,
    width: f32,
) -> Result<(BrokenLine, usize, f32), f32> {
    let (mut x, mut room) = (left, width);
    let (mut line, mut next) = breaker.peek(room);
    // The line's height decides what it meets; settle on a stretch in a few rounds.
    for _ in 0..4 {
        let (want_x, want_room) = match free_span(obstacles, top, line.height(), left, width) {
            Span::Full => (left, width),
            Span::Part(x, room) => (x, room),
            Span::Blocked(below) => return Err(below),
        };
        if (want_x - x).abs() < 0.01 && (want_room - room).abs() < 0.01 {
            break;
        }
        (x, room) = (want_x, want_room);
        (line, next) = breaker.peek(room);
    }
    Ok((line, next, x))
}

#[cfg(test)]
#[path = "wrap_test.rs"]
mod tests;
