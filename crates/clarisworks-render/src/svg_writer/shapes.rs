//! SVG elements for shapes, with the object's line and fill style.

use clarisworks::{GraphicStyle, ObjectKind, PlacedObject, Point, PolygonPoint, Rect};
use std::fmt::Write;

/// `fill`, `stroke` and `stroke-width` attributes for a style.
fn paint(style: &GraphicStyle, fill_allowed: bool) -> String {
    let fill = match style.fill_paint() {
        Some(color) if fill_allowed && style.has_fill() => color.hex(),
        _ => "none".into(),
    };
    match style.line_paint() {
        Some(color) if style.has_line() => {
            format!(
                "fill=\"{fill}\" stroke=\"{}\" stroke-width=\"{}\"",
                color.hex(),
                style.line_width
            )
        }
        _ => format!("fill=\"{fill}\" stroke=\"none\""),
    }
}

pub(crate) fn rotation(placed: &PlacedObject) -> String {
    let b = placed.bounds;
    // AppleWorks turns counter-clockwise (libmwaw rotates by the negated angle); SVG's
    // `rotate` turns clockwise on its y-down canvas.
    match placed.object.rotation {
        0 => String::new(),
        degrees => format!(
            " transform=\"rotate({} {} {})\"",
            -i32::from(degrees),
            f32::midpoint(b.left, b.right),
            f32::midpoint(b.top, b.bottom)
        ),
    }
}

fn moved(point: Point, offset: (f32, f32)) -> Point {
    Point {
        x: point.x + offset.0,
        y: point.y + offset.1,
    }
}

/// Draws a shape object; kinds without a drawing of their own are skipped.
pub(crate) fn shape(placed: &PlacedObject, out: &mut String) {
    let b = placed.bounds;
    let style = &placed.object.style;
    let turn = rotation(placed);
    let element = match &placed.object.kind {
        ObjectKind::Polygon { points, closed, .. } if !points.is_empty() => {
            format!("<path d=\"{}\"", polygon_path(points, *closed, placed.offset))
        }
        // A polygon whose points were not found is drawn as its bounding box.
        ObjectKind::Rectangle | ObjectKind::Polygon { .. } => rect(b, 0.0, 0.0),
        ObjectKind::RoundRect {
            corner_width,
            corner_height,
        } => rect(b, *corner_width, *corner_height),
        ObjectKind::Oval => format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
            f32::midpoint(b.left, b.right),
            f32::midpoint(b.top, b.bottom),
            b.width() / 2.0,
            b.height() / 2.0
        ),
        ObjectKind::Line { start, end } => {
            let (s, e) = (moved(*start, placed.offset), moved(*end, placed.offset));
            let _ = writeln!(
                out,
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" {}{turn}/>",
                s.x,
                s.y,
                e.x,
                e.y,
                paint(style, false)
            );
            return;
        }
        ObjectKind::Arc {
            start_angle,
            sweep_angle,
        } => format!("<path d=\"{}\"", arc_path(b, *start_angle, *sweep_angle)),
        ObjectKind::Chart(_) | ObjectKind::Movie | ObjectKind::QuickTime { .. } | ObjectKind::Unknown(_) => {
            placeholder(b, "object", out);
            return;
        }
        _ => return,
    };
    let _ = writeln!(out, "{element} {}{turn}/>", paint(style, true));
}

fn rect(b: Rect, rx: f32, ry: f32) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{rx}\" ry=\"{ry}\"",
        b.left,
        b.top,
        b.width(),
        b.height()
    )
}

/// A pie wedge: QuickDraw angles run clockwise from 12 o'clock.
fn arc_path(b: Rect, start: i16, sweep: i16) -> String {
    let (cx, cy, rx, ry) = (
        f32::midpoint(b.left, b.right),
        f32::midpoint(b.top, b.bottom),
        b.width() / 2.0,
        b.height() / 2.0,
    );
    let at = |degrees: f32| {
        let r = degrees.to_radians();
        (cx + rx * r.sin(), cy - ry * r.cos())
    };
    let (from, to) = (f32::from(start), f32::from(start) + f32::from(sweep));
    let ((x0, y0), (x1, y1)) = (at(from), at(to));
    let large = u8::from(sweep.unsigned_abs() > 180);
    let clockwise = u8::from(sweep > 0);
    format!("M{cx} {cy} L{x0} {y0} A{rx} {ry} 0 {large} {clockwise} {x1} {y1} Z")
}

/// Straight segments, or cubic curves through smooth vertices.
fn polygon_path(points: &[PolygonPoint], closed: bool, offset: (f32, f32)) -> String {
    let first = moved(points[0].at, offset);
    let mut d = format!("M{} {}", first.x, first.y);
    let mut segments: Vec<(&PolygonPoint, &PolygonPoint)> =
        points.windows(2).map(|w| (&w[0], &w[1])).collect();
    if closed && points.len() > 2 {
        segments.push((&points[points.len() - 1], &points[0]));
    }
    for (from, to) in segments {
        let end = moved(to.at, offset);
        if from.smooth || to.smooth {
            let (c1, c2) = (
                moved(from.control_after, offset),
                moved(to.control_before, offset),
            );
            let _ = write!(d, " C{} {} {} {} {} {}", c1.x, c1.y, c2.x, c2.y, end.x, end.y);
        } else {
            let _ = write!(d, " L{} {}", end.x, end.y);
        }
    }
    if closed {
        d.push_str(" Z");
    }
    d
}

/// A text frame's own fill and border.
pub(crate) fn frame_background(placed: &PlacedObject, out: &mut String) {
    let style = &placed.object.style;
    if style.has_fill() || style.has_line() {
        let _ = writeln!(out, "{} {}/>", rect(placed.bounds, 0.0, 0.0), paint(style, true));
    }
}

/// A light dashed box with a label, for content not rendered here.
pub(crate) fn placeholder(b: Rect, label: &str, out: &mut String) {
    let _ = writeln!(
        out,
        "{} fill=\"#f4f4f4\" stroke=\"#bbbbbb\" stroke-dasharray=\"3 2\"/>\n\
         <text x=\"{}\" y=\"{}\" font-size=\"7\" fill=\"#999999\" font-family=\"sans-serif\">{label}</text>",
        rect(b, 0.0, 0.0),
        b.left + 2.0,
        b.top + 8.0
    );
}
