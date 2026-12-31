//! Shapes and table grids as SVG elements in page coordinates (1 user unit = 1 point).

use super::escape::num;
use super::svg_gradient::gradient_definition;
use super::svg_pattern::{pattern_definition, rotation_attribute};
use super::text::hex_color;
use crate::model::{Rect, ShapeGeometry, ShapeItem, TableItem};
use crate::style::Rgb;
use std::fmt::Write;

/// Grey of the table grid, as in the PDF writer.
const GRID_GREY: Rgb = Rgb {
    red: 128,
    green: 128,
    blue: 128,
};

/// Width of the table grid, as in the PDF writer.
const GRID_WIDTH: f32 = 0.5;

/// Lines thinner than this many points (one CSS pixel) are drawn one pixel wide.
pub const THINNEST_LINE: f32 = 0.75;

/// ` stroke-width="…"` for a line `width` points wide. PDF viewers draw every line at least
/// one device pixel wide, so a QuickDraw hairline (1/64 point) or a half-point grid shows
/// as a crisp pixel line there; a browser draws it to scale, faint or invisible. A line
/// thinner than one CSS pixel is therefore drawn one CSS pixel wide at any zoom
/// (`vector-effect: non-scaling-stroke`, ADR 0049); patterned lines keep their width.
#[must_use]
pub fn stroke_width(width: f32) -> String {
    if width < THINNEST_LINE || !width.is_finite() {
        " stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"".to_string()
    } else {
        format!(" stroke-width=\"{}\"", num(width))
    }
}

/// One shape as an SVG element; `None` for a polyline without points.
#[must_use]
pub fn shape_element(shape: &ShapeItem) -> Option<String> {
    let mut out = match &shape.geometry {
        ShapeGeometry::Line { from, to } => format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
            num(from.0),
            num(from.1),
            num(to.0),
            num(to.1)
        ),
        ShapeGeometry::Rectangle(rect) => rect_element(*rect, 0.0),
        ShapeGeometry::RoundRect { rect, radius } => rect_element(*rect, *radius),
        ShapeGeometry::Oval(rect) => format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
            num(rect.x + rect.width / 2.0),
            num(rect.y + rect.height / 2.0),
            num(rect.width.abs() / 2.0),
            num(rect.height.abs() / 2.0)
        ),
        ShapeGeometry::Polyline { points, closed } => {
            if points.is_empty() {
                return None;
            }
            let tag = if *closed { "polygon" } else { "polyline" };
            let list: Vec<String> = points
                .iter()
                .map(|(x, y)| format!("{},{}", num(*x), num(*y)))
                .collect();
            format!("<{tag} points=\"{}\"", list.join(" "))
        }
    };
    let mut fill = shape.fill.map_or_else(|| "none".to_string(), hex_color);
    let mut defs = String::new();
    if let Some(gradient) = &shape.gradient {
        let (id, definition) = gradient_definition(gradient);
        defs.push_str(&definition);
        fill = format!("url(#{id})");
    } else if let (Some(pattern), Some(_)) = (&shape.fill_pattern, shape.fill) {
        let (id, definition) = pattern_definition(pattern, shape.pattern_origin());
        defs.push_str(&definition);
        fill = format!("url(#{id})");
    }
    out.insert_str(0, &defs);
    let _ = write!(out, " fill=\"{fill}\"");
    if let Some(stroke) = shape.stroke {
        let paint = match &shape.stroke_pattern {
            Some(pattern) => {
                let (id, definition) = pattern_definition(pattern, shape.pattern_origin());
                out.insert_str(0, &definition);
                format!("url(#{id})")
            }
            None => hex_color(stroke),
        };
        // A patterned line keeps its width: its tile is in page units, so a one-pixel line
        // would sample it far darker than the PDF draws it (measured, ADR 0049).
        let width = match &shape.stroke_pattern {
            Some(_) => format!(" stroke-width=\"{}\"", num(shape.stroke_width.max(0.0))),
            None => stroke_width(shape.stroke_width),
        };
        let _ = write!(out, " stroke=\"{paint}\"{width}");
        if matches!(shape.geometry, ShapeGeometry::Line { .. }) {
            // QuickDraw's square pen covers half its width past the ends (ADR 0077).
            out.push_str(" stroke-linecap=\"square\"");
        }
    }
    out.push_str(&rotation_attribute(shape.rotation.as_ref()));
    out.push_str("/>");
    Some(out)
}

/// A rectangle with corners of `radius`, clamped to half the sides.
fn rect_element(rect: Rect, radius: f32) -> String {
    let (width, height) = (rect.width.max(0.0), rect.height.max(0.0));
    let mut out = format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
        num(rect.x),
        num(rect.y),
        num(width),
        num(height)
    );
    let rx = radius.min(width / 2.0).min(height / 2.0);
    if rx > 0.0 {
        let _ = write!(out, " rx=\"{}\"", num(rx));
    }
    out
}

/// The cell grid of `table` as one `<path>`; `None` when the table has no grid.
#[must_use]
pub fn grid_element(table: &TableItem) -> Option<String> {
    if !table.grid {
        return None;
    }
    let rect = table.rect;
    let total_width: f32 = table.column_widths.iter().sum();
    let total_height: f32 = table.row_heights.iter().sum();
    let mut path = String::new();
    let mut x = rect.x;
    for width in std::iter::once(&0.0).chain(&table.column_widths) {
        x += width;
        let _ = write!(path, "M{} {}V{}", num(x), num(rect.y), num(rect.y + total_height));
    }
    let mut y = rect.y;
    for height in std::iter::once(&0.0).chain(&table.row_heights) {
        y += height;
        let _ = write!(path, "M{} {}H{}", num(rect.x), num(y), num(rect.x + total_width));
    }
    Some(format!(
        "<path d=\"{path}\" fill=\"none\" stroke=\"{}\"{}/>",
        hex_color(GRID_GREY),
        stroke_width(GRID_WIDTH)
    ))
}

#[cfg(test)]
#[path = "svg_test.rs"]
mod tests;
