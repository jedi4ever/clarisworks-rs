//! Graphic objects placed by `Document::layout()` as vector shapes: geometry in page
//! points (polygon points and line ends moved like the object's bounds), fill and line
//! colours as they look on screen (`GraphicStyle::fill_paint`, `line_paint`).
//! Gradient fills come with their mean colour as `fill`, two-colour patterns with their
//! mean colour plus the tiled pattern (`fill_pattern`, `stroke_pattern`). A stored
//! rotation turns the whole shape about the centre of its bounds.

use super::gradient_fill::{gradient_fill, mean_colour};
use crate::model::{PatternFill, Rect, RenderItem, Rotation, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::{Document, FillKind, ObjectKind, PlacedObject, Point, PolygonPoint};
use print_grid::{as_printed, placed_point, printed_rect};

#[path = "print_grid.rs"]
pub(super) mod print_grid;
#[path = "print_pen.rs"]
pub(super) mod print_pen;

/// Samples per Bézier segment of a smoothed polygon and per 90° of an arc.
const CURVE_STEPS: usize = 8;

/// The shape for a placed object, or `None` when it is not a drawn shape (frames,
/// groups, pictures) or paints nothing.
#[must_use]
pub fn shape_item(doc: &Document, placed: &PlacedObject) -> Option<RenderItem> {
    shape_item_on(doc, placed, false)
}

/// [`shape_item`] where AppleWorks prints it: on whole points, an odd pen half a point up
/// and left (`print_grid`, ADR 0077).
#[must_use]
pub fn printed_shape_item(doc: &Document, placed: &PlacedObject) -> Option<RenderItem> {
    shape_item_on(doc, placed, true)
}

fn shape_item_on(doc: &Document, placed: &PlacedObject, printed: bool) -> Option<RenderItem> {
    let style = &placed.object.style;
    let gradient = (style.fill_kind == FillKind::Gradient)
        .then(|| doc.gradient(style.fill_pattern))
        .flatten();
    let fill = match &gradient {
        Some(gradient) => Some(mean_colour(gradient)),
        None => style
            .has_fill()
            .then(|| style.fill_paint())
            .flatten()
            .map(pdf_rgb),
    };
    let stroke = style
        .has_line()
        .then(|| style.line_paint())
        .flatten()
        .map(pdf_rgb);
    let geometry = geometry(placed, fill.is_some(), printed)?;
    if fill.is_none() && stroke.is_none() {
        return None;
    }
    let pattern = |rows: Option<[u8; 8]>, colour: Option<clarisworks::Rgb>| {
        Some(PatternFill {
            rows: rows?,
            foreground: pdf_rgb(colour?),
            background: Rgb::WHITE,
        })
    };
    let shape = ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width: style.line_width,
        gradient: gradient.map(|g| gradient_fill(&g, bounds_rect(placed))),
        fill_pattern: fill.and_then(|_| pattern(style.fill_pattern_rows(), style.fill_color)),
        stroke_pattern: stroke.and_then(|_| pattern(style.line_pattern_rows(), style.line_color)),
        rotation: object_rotation(placed),
    };
    Some(RenderItem::Shape(if printed { as_printed(shape) } else { shape }))
}

/// The object's stored rotation about the centre of its (unrotated) bounds.
#[must_use]
pub fn object_rotation(placed: &PlacedObject) -> Option<Rotation> {
    let b = placed.bounds;
    Rotation::about(
        f32::from(placed.object.rotation),
        (f32::midpoint(b.left, b.right), f32::midpoint(b.top, b.bottom)),
    )
}

/// A frame's bounds as a model rectangle.
#[must_use]
pub fn bounds_rect(placed: &PlacedObject) -> Rect {
    let b = placed.bounds;
    Rect {
        x: b.left,
        y: b.top,
        width: b.width(),
        height: b.height(),
    }
}

pub(super) fn pdf_rgb(color: clarisworks::Rgb) -> Rgb {
    Rgb {
        red: color.r,
        green: color.g,
        blue: color.b,
    }
}

pub(super) fn geometry(placed: &PlacedObject, filled: bool, printed: bool) -> Option<ShapeGeometry> {
    let rect = if printed {
        printed_rect(placed)
    } else {
        bounds_rect(placed)
    };
    let moved = |p: Point| placed_point(placed, p, printed);
    Some(match &placed.object.kind {
        ObjectKind::Rectangle => ShapeGeometry::Rectangle(rect),
        ObjectKind::RoundRect {
            corner_width,
            corner_height,
        } => ShapeGeometry::RoundRect {
            rect,
            radius: corner_width.min(*corner_height).max(0.0),
        },
        ObjectKind::Oval => ShapeGeometry::Oval(rect),
        ObjectKind::Line { start, end } => ShapeGeometry::Line {
            from: moved(*start),
            to: moved(*end),
        },
        ObjectKind::Arc {
            start_angle,
            sweep_angle,
        } => arc(rect, f32::from(*start_angle), f32::from(*sweep_angle), filled),
        ObjectKind::Polygon { points, closed, .. } if points.len() >= 2 => ShapeGeometry::Polyline {
            points: polygon_points(points, *closed, &moved),
            closed: *closed,
        },
        _ => return None,
    })
}

/// A QuickDraw arc of the oval in `rect`: angles clockwise from 12 o'clock; a filled
/// arc is a pie wedge through the centre.
// Step counts are small positive numbers.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn arc(rect: Rect, start: f32, sweep: f32, filled: bool) -> ShapeGeometry {
    let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let (rx, ry) = (rect.width / 2.0, rect.height / 2.0);
    let steps = ((sweep.abs() / 90.0).ceil() as usize).max(1) * CURVE_STEPS;
    let mut points: Vec<(f32, f32)> = (0..=steps)
        .map(|i| {
            let angle = (start + sweep * i as f32 / steps as f32).to_radians();
            (cx + rx * angle.sin(), cy - ry * angle.cos())
        })
        .collect();
    if filled {
        points.push((cx, cy));
    }
    ShapeGeometry::Polyline {
        points,
        closed: filled,
    }
}

/// Vertices, with smooth segments sampled along their cubic Bézier curve.
// Step counts are small.
#[allow(clippy::cast_precision_loss)]
fn polygon_points(
    points: &[PolygonPoint],
    closed: bool,
    moved: &dyn Fn(Point) -> (f32, f32),
) -> Vec<(f32, f32)> {
    let mut out = vec![moved(points[0].at)];
    let segments = if closed { points.len() } else { points.len() - 1 };
    for i in 0..segments {
        let (a, b) = (&points[i], &points[(i + 1) % points.len()]);
        if a.smooth || b.smooth {
            let [p0, p1, p2, p3] = [a.at, a.control_after, b.control_before, b.at].map(moved);
            for step in 1..=CURVE_STEPS {
                let t = step as f32 / CURVE_STEPS as f32;
                out.push(cubic(p0, p1, p2, p3, t));
            }
        } else if i + 1 < points.len() {
            out.push(moved(b.at));
        }
    }
    out
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let mix = |a: f32, b: f32, c: f32, d: f32| {
        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
    };
    (mix(p0.0, p1.0, p2.0, p3.0), mix(p0.1, p1.1, p2.1, p3.1))
}
