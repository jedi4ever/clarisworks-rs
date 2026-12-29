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
