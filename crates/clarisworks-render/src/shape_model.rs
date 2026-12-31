//! Vector shapes of the layout model (re-exported from [`crate::model`]).

use crate::model::Rect;
use crate::shape_paint::{PatternFill, Rotation};
use crate::style::Rgb;

/// The outline of a vector shape, in absolute page coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum ShapeGeometry {
    /// A straight line.
    Line {
        /// Start point.
        from: (f32, f32),
        /// End point.
        to: (f32, f32),
    },
    /// An axis-aligned rectangle.
    Rectangle(Rect),
    /// Rectangle with corner radius.
    RoundRect {
        /// The rectangle.
        rect: Rect,
        /// The corner radius in points.
        radius: f32,
    },
    /// An ellipse inscribed in the rectangle.
    Oval(Rect),
    /// Points joined in order; closed polygons repeat no point.
    Polyline {
        /// The points in order.
        points: Vec<(f32, f32)>,
        /// Whether the last point joins the first.
        closed: bool,
    },
}

/// A shape with its fill and stroke (`None` means not painted).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeItem {
    /// The outline.
    pub geometry: ShapeGeometry,
    /// Fill colour (`None`: not filled).
    pub fill: Option<Rgb>,
    /// Line colour (`None`: no line).
    pub stroke: Option<Rgb>,
    /// Line width in points.
    pub stroke_width: f32,
    /// A gradient painted instead of `fill` (which then holds its mean colour).
    pub gradient: Option<GradientFill>,
    /// A tiled pattern painted instead of `fill` (which then holds its mean colour).
    pub fill_pattern: Option<PatternFill>,
    /// A tiled pattern the line is drawn with instead of `stroke` (its mean colour).
    pub stroke_pattern: Option<PatternFill>,
    /// The whole shape (geometry and paints) turned about a centre.
    pub rotation: Option<Rotation>,
}

impl ShapeItem {
    /// Where the shape's pattern tiles start: the top-left corner of what its paint covers,
    /// the outline's box grown by half the pen. AppleWorks prints a patterned fill as an
    /// image of that box whose first pixel is the pattern's first (synthetic `ds_pat_phase`:
    /// a checkerboard and a diagonal at x offsets 0, 3 and 5 all start at their own corner;
    /// ADR 0077).
    #[must_use]
    pub fn pattern_origin(&self) -> (f32, f32) {
        let (x, y) = match &self.geometry {
            ShapeGeometry::Line { from, to } => (from.0.min(to.0), from.1.min(to.1)),
            ShapeGeometry::Rectangle(rect)
            | ShapeGeometry::Oval(rect)
            | ShapeGeometry::RoundRect { rect, .. } => (rect.x, rect.y),
            ShapeGeometry::Polyline { points, .. } => {
                points.iter().fold((f32::INFINITY, f32::INFINITY), |(x, y), p| {
                    (x.min(p.0), y.min(p.1))
                })
            }
        };
        let half = if self.stroke.is_some() {
            self.stroke_width / 2.0
        } else {
            0.0
        };
        let (x, y) = (x - half, y - half);
        if x.is_finite() && y.is_finite() {
            (x, y)
        } else {
            (0.0, 0.0)
        }
    }
}

/// A gradient fill in absolute page coordinates; stops are (offset 0..=1, colour),
/// ascending, and the end colours carry on beyond the geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct GradientFill {
    /// Where offsets 0 and 1 lie.
    pub geometry: GradientGeometry,
    /// (offset, colour) stops, ascending.
    pub stops: Vec<(f32, Rgb)>,
}

/// Where a gradient's offsets lie on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientGeometry {
    /// Offset 0 at `from`, 1 at `to`, constant across the line.
    Linear {
        /// Where offset 0 lies.
        from: (f32, f32),
        /// Where offset 1 lies.
        to: (f32, f32),
    },
    /// Offset 0 at `centre`, 1 on the circle of `radius`.
    Radial {
        /// Where offset 0 lies.
        centre: (f32, f32),
        /// Distance from `centre` where offset 1 lies, in points.
        radius: f32,
    },
}
