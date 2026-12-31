//! How AppleWorks's QuickDraw pen sits on whole-point outlines (ADR 0077): a pen `p` points
//! wide is a square covering `[x - ⌈p/2⌉, x - ⌈p/2⌉ + p]` round an outline point `x`, so an
//! odd pen's centre line hangs half a point up and left of the edge, an even one is centred,
//! and a line is the hull its square sweeps from end to end. A hairline (4/256 point) is a
//! one-point pen drawn inside: its centre half a point down and right.
//!
//! Evidence (synthetic `ds_frac_*` and `ds_lines` drawings, `draw_style_specs.py`; public
//! prints): level lines of pens 1, 3 and 6 from 100 to 300 print as `201 99 …`, `203 98 …` and
//! `206 97 … @c` (centres 119.5, 159.5, 200 for ends at 120, 160, 200); slanted ones as the
//! hexagon of both pen squares (`347 183 -6 6 453 207 6 347 177 @a` for pen 6 from (350, 180)
//! to (450, 210)); rounded rectangles stroke at the corner radius less half the pen (`9.5 @s`
//! for radius 10, pen 1); hairline frames of public `Registration101` print at their bounds
//! plus half a point.

use crate::model::{Rect, ShapeGeometry, ShapeItem};

/// How far up and left a pen of `width` points draws its centre line from an outline: half a
/// point for odd whole widths, none for even ones, half a point down and right for hairlines.
#[must_use]
pub fn pen_shift(width: f32) -> f32 {
    if width < 1.0 {
        -0.5
    } else {
        (width / 2.0).ceil() - width / 2.0
    }
}

/// `shape` (outline on whole points) with its pen where AppleWorks prints it.
#[must_use]
pub fn as_printed(mut shape: ShapeItem) -> ShapeItem {
    if shape.stroke.is_none() {
        return shape;
    }
    let width = shape.stroke_width;
    if let (ShapeGeometry::Line { from, to }, true) = (&shape.geometry, width >= 1.0) {
        shape.geometry = ShapeGeometry::Polyline {
            points: pen_sweep(*from, *to, width),
            closed: true,
        };
        (shape.fill, shape.fill_pattern, shape.gradient) = (shape.stroke, shape.stroke_pattern, None);
        (shape.stroke, shape.stroke_pattern) = (None, None);
        return shape;
    }
    let shift = pen_shift(width);
    shape.geometry = match moved(shape.geometry, -shift, -shift) {
        ShapeGeometry::RoundRect { rect, radius } if width >= 1.0 => ShapeGeometry::RoundRect {
            rect,
            radius: (radius - width / 2.0).max(0.0),
        },
        other => other,
    };
    shape
}

/// The area a square pen of `width` covers moving from `from` to `to`: the convex hull of the
/// pen squares at both ends, clockwise from the top-left.
#[must_use]
pub fn pen_sweep(from: (f32, f32), to: (f32, f32), width: f32) -> Vec<(f32, f32)> {
    let lo = -(width / 2.0).ceil();
    let mut corners: Vec<(f32, f32)> = [from, to]
        .iter()
        .flat_map(|&(x, y)| {
            let (a, b) = (lo, lo + width);
            [(x + a, y + a), (x + b, y + a), (x + b, y + b), (x + a, y + b)]
        })
        .collect();
    corners.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
    corners.dedup();
    convex_hull(&corners)
}

/// Andrew's monotone chain over points sorted by x then y.
fn convex_hull(sorted: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let cross =
        |o: (f32, f32), a: (f32, f32), b: (f32, f32)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(f32, f32)> = Vec::new();
    for pass in [false, true] {
        let start = hull.len();
        let points: Vec<(f32, f32)> = if pass {
            sorted.iter().rev().copied().collect()
        } else {
            sorted.to_vec()
        };
        for p in points {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// `geometry` moved by `(dx, dy)`.
#[must_use]
pub fn moved(geometry: ShapeGeometry, dx: f32, dy: f32) -> ShapeGeometry {
    let rect = |r: Rect| Rect {
        x: r.x + dx,
        y: r.y + dy,
        ..r
    };
    match geometry {
        ShapeGeometry::Line { from, to } => ShapeGeometry::Line {
            from: (from.0 + dx, from.1 + dy),
            to: (to.0 + dx, to.1 + dy),
        },
        ShapeGeometry::Rectangle(r) => ShapeGeometry::Rectangle(rect(r)),
        ShapeGeometry::RoundRect { rect: r, radius } => ShapeGeometry::RoundRect {
            rect: rect(r),
            radius,
        },
        ShapeGeometry::Oval(r) => ShapeGeometry::Oval(rect(r)),
        ShapeGeometry::Polyline { points, closed } => ShapeGeometry::Polyline {
            points: points.into_iter().map(|(x, y)| (x + dx, y + dy)).collect(),
            closed,
        },
    }
}

#[cfg(test)]
#[path = "print_pen_test.rs"]
mod tests;
