//! Irregular text wrap (ADR 0064): the keep-out of a shape with wrap set to irregular is its
//! own outline, not its box, as AppleWorks 6 prints it (synthetic documents of
//! `tools/emulator/wrap_shapes_specs.py`). Ovals, rounded rectangles, arcs (their pie wedge)
//! and polygons keep text out of their outline grown by half the pen (the stroke's outer
//! edge), lines out of their printed stroke (QuickDraw's square pen, centred, from pen 2 on a
//! point wider right and below, ADR 0067); then the gutter
//! grows that by its width all round, above and below too (square growth: a line meets the
//! outline when it comes within the gutter of it vertically). Rectangles, rotated objects
//! (the unrotated shape counts), pictures (their bounds, whatever they show) and frames keep
//! the box of a regular wrap. The outline comes as slices [`OUTLINE_SLICE`] tall, each the
//! shape's widest span over its band.

use crate::layout::OUTLINE_SLICE;
use crate::model::{Rect, ShapeGeometry};

/// Distance between boundary samples, in points.
const STEP: f32 = 0.25;

/// A slice's span (left, right), `None` when the outline misses it.
type Span = Option<(f32, f32)>;

/// Vertices on an oval or a rounded rectangle's corner, per quarter turn.
const QUARTER: usize = 90;

/// The keep-out slices of `geometry` with pen width `pen` and wrap gutter `gutter`, or `None`
/// when its box is its keep-out (a rectangle).
#[must_use]
pub fn outline_slices(geometry: &ShapeGeometry, pen: f32, gutter: f32) -> Option<Vec<Rect>> {
    let (path, closed) = match geometry {
        ShapeGeometry::Rectangle(_) => return None,
        ShapeGeometry::Oval(rect) => (round_rect(*rect, rect.width / 2.0, rect.height / 2.0), true),
        ShapeGeometry::RoundRect { rect, radius } => {
            let r = radius.min(rect.width / 2.0).min(rect.height / 2.0);
            (round_rect(*rect, r, r), true)
        }
        ShapeGeometry::Line { from, to } => (vec![*from, *to], false),
        ShapeGeometry::Polyline { points, closed } => (points.clone(), *closed),
    };
    let half = pen.max(0.0) / 2.0;
    let reach = if closed {
        Reach::Disc(half)
    } else {
        Reach::Square(half, stroke_reach(pen))
    };
    let (top, rows) = rows(&densify(&path, closed), reach)?;
    Some(grown(top, &rows, gutter.max(0.0)))
}

/// How far round a point of the path text keeps out (before the gutter): a disc of half the
/// pen (an outline's stroke), or a line's square pen reaching left and up by the first
/// value, right and down by the second.
#[derive(Clone, Copy)]
enum Reach {
    Disc(f32),
    Square(f32, f32),
}

/// How far text keeps right of and below a line's (or an open path's) centre for pen width
/// `pen`: half the pen, and a point more from pen 2 on, where left and above it keeps half
/// the pen (`drawing_wrap_specs.py` `ln_*`: vertical lines at pens 2, 4, 8, 12 start the
/// text 2, 3, 5, 7 points right of the line; pen 1 at the line).
fn stroke_reach(pen: f32) -> f32 {
    let half = pen.max(0.0) / 2.0;
    if pen >= 2.0 {
        half + 1.0
    } else {
        half
    }
}

/// Corners of radii `rx`, `ry` round `rect`, clockwise from its top edge (an oval when they
/// are half its size).
// Small vertex counts.
#[allow(clippy::cast_precision_loss)]
fn round_rect(rect: Rect, rx: f32, ry: f32) -> Vec<(f32, f32)> {
    let (left, top) = (rect.x + rx, rect.y + ry);
    let (right, bottom) = (rect.right() - rx, rect.bottom() - ry);
    let centres = [(right, top), (right, bottom), (left, bottom), (left, top)];
    let mut points = Vec::with_capacity(4 * (QUARTER + 1));
    for (quarter, (cx, cy)) in centres.into_iter().enumerate() {
        for step in 0..=QUARTER {
            let turn = (quarter * QUARTER + step) as f32 / (4 * QUARTER) as f32;
            let angle = turn * std::f32::consts::TAU;
            points.push((cx + rx * angle.sin(), cy - ry * angle.cos()));
        }
    }
    points
}

/// The path's points with samples at most [`STEP`] apart along every segment.
// Sample counts are small positive numbers.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn densify(path: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let segments = if closed {
        path.len()
    } else {
        path.len().saturating_sub(1)
    };
    for i in 0..segments {
        let ((x0, y0), (x1, y1)) = (path[i], path[(i + 1) % path.len()]);
        let steps = ((x1 - x0).hypot(y1 - y0) / STEP).ceil().max(1.0) as usize;
        out.extend((0..steps).map(|s| {
            let t = s as f32 / steps as f32;
            (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
        }));
    }
    if !closed {
        out.extend(path.last().copied());
    }
    out
}

/// The top of the first slice and each slice's span (left, right) of the points grown by
/// `reach`: a disc (an outline's stroke) or QuickDraw's square pen (a line's stroke as
/// AppleWorks prints it); `None` without points.
// Slice indexes are small and positive.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn rows(points: &[(f32, f32)], reach: Reach) -> Option<(f32, Vec<Span>)> {
    let (before, after) = match reach {
        Reach::Disc(grow) => (grow, grow),
        Reach::Square(before, after) => (before, after),
    };
    let low = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let high = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    if !low.is_finite() {
        return None;
    }
    let top = ((low - before) / OUTLINE_SLICE).floor() * OUTLINE_SLICE;
    let count = ((high + after - top) / OUTLINE_SLICE).floor() as usize + 1;
    let mut rows = vec![None; count];
    for &(x, y) in points {
        let first = ((y - before - top) / OUTLINE_SLICE).floor().max(0.0) as usize;
        let last = (((y + after - top) / OUTLINE_SLICE).floor() as usize).min(count - 1);
        for (index, row) in rows.iter_mut().enumerate().take(last + 1).skip(first) {
            let band = top + index as f32 * OUTLINE_SLICE;
            let (left, right) = match reach {
                Reach::Square(..) => (before, after),
                Reach::Disc(grow) => {
                    let dy = (band - y).max(y - band - OUTLINE_SLICE).max(0.0);
                    if dy > grow {
                        continue;
                    }
                    let half = (grow * grow - dy * dy).sqrt();
                    (half, half)
                }
            };
            let (from, to) = row.unwrap_or((x - left, x + right));
            *row = Some((from.min(x - left), to.max(x + right)));
        }
    }
    Some((top, rows))
}

/// The slices of `rows` grown by `gutter` all round: each slice spans the rows within the
/// gutter above and below it, widened by the gutter on both sides.
// Slice counts are small.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn grown(top: f32, rows: &[Span], gutter: f32) -> Vec<Rect> {
    let reach = (gutter / OUTLINE_SLICE).ceil() as usize;
    (0..rows.len() + 2 * reach)
        .filter_map(|index| {
            let near = rows.get(index.saturating_sub(2 * reach)..(index + 1).min(rows.len()))?;
            let (from, to) = near
                .iter()
                .flatten()
                .copied()
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
            Some(Rect {
                x: from - gutter,
                y: top + (index as f32 - reach as f32) * OUTLINE_SLICE,
                width: to - from + 2.0 * gutter,
                height: OUTLINE_SLICE,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "wrap_outline_test.rs"]
mod tests;
