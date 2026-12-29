//! Vector shapes and table grids as PDF paths.

use super::gradient::gradient_paint;
use super::text::fill;
use crate::model::{Rect, ShapeGeometry, ShapeItem, TableItem};
use crate::style::Rgb;
use krilla::geom::{Path, PathBuilder};
use krilla::num::NormalizedF32;
use krilla::paint::Stroke;
use krilla::surface::Surface;

/// Control-point distance for a quarter ellipse made of one cubic Bézier curve.
const KAPPA: f32 = 0.552_284_8;

/// Fills and strokes one shape.
pub fn draw_shape(surface: &mut Surface, shape: &ShapeItem) {
    let Some(path) = shape_path(&shape.geometry) else {
        return;
    };
    let paint = match &shape.gradient {
        Some(gradient) => Some(gradient_paint(gradient)),
        None => shape.fill.map(fill),
    };
    surface.set_fill(paint);
    surface.set_stroke(shape.stroke.map(|color| stroke(color, shape.stroke_width)));
    surface.draw_path(&path);
    surface.set_stroke(None);
}

/// Draws the cell grid (when asked) and the text of every cell.
pub fn draw_table_grid(surface: &mut Surface, table: &TableItem) {
    if !table.grid {
        return;
    }
    let mut builder = PathBuilder::new();
    let rect = table.rect;
    let mut x = rect.x;
    for width in std::iter::once(&0.0).chain(&table.column_widths) {
        x += width;
        builder.move_to(x, rect.y);
        builder.line_to(x, rect.y + table.row_heights.iter().sum::<f32>());
    }
    let mut y = rect.y;
    for height in std::iter::once(&0.0).chain(&table.row_heights) {
        y += height;
        builder.move_to(rect.x, y);
        builder.line_to(rect.x + table.column_widths.iter().sum::<f32>(), y);
    }
    if let Some(path) = builder.finish() {
        surface.set_fill(None);
        surface.set_stroke(Some(stroke(
            Rgb {
                red: 128,
                green: 128,
                blue: 128,
            },
            0.5,
        )));
        surface.draw_path(&path);
        surface.set_stroke(None);
    }
}

fn stroke(color: Rgb, width: f32) -> Stroke {
    Stroke {
        paint: krilla::color::rgb::Color::new(color.red, color.green, color.blue).into(),
        width,
        opacity: NormalizedF32::ONE,
        ..Stroke::default()
    }
}

/// The outline of a shape; `None` for degenerate geometry.
fn shape_path(geometry: &ShapeGeometry) -> Option<Path> {
    let mut b = PathBuilder::new();
    match geometry {
        ShapeGeometry::Line { from, to } => {
            b.move_to(from.0, from.1);
            b.line_to(to.0, to.1);
        }
        ShapeGeometry::Rectangle(rect) => rounded(&mut b, *rect, 0.0),
        ShapeGeometry::RoundRect { rect, radius } => rounded(&mut b, *rect, *radius),
        ShapeGeometry::Oval(rect) => rounded(&mut b, *rect, f32::INFINITY),
        ShapeGeometry::Polyline { points, closed } => {
            let (first, rest) = points.split_first()?;
            b.move_to(first.0, first.1);
            for point in rest {
                b.line_to(point.0, point.1);
            }
            if *closed {
                b.close();
            }
        }
    }
    b.finish()
}

/// A rectangle with corners of `radius`, clamped to half the sides (so infinity is an oval).
fn rounded(b: &mut PathBuilder, rect: Rect, radius: f32) {
    let rx = radius.min(rect.width / 2.0).max(0.0);
    let ry = radius.min(rect.height / 2.0).max(0.0);
    let (left, top, right, bottom) = (rect.x, rect.y, rect.right(), rect.bottom());
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    b.move_to(left + rx, top);
    b.line_to(right - rx, top);
    b.cubic_to(right - rx + kx, top, right, top + ry - ky, right, top + ry);
    b.line_to(right, bottom - ry);
    b.cubic_to(
        right,
        bottom - ry + ky,
        right - rx + kx,
        bottom,
        right - rx,
        bottom,
    );
    b.line_to(left + rx, bottom);
    b.cubic_to(left + rx - kx, bottom, left, bottom - ry + ky, left, bottom - ry);
    b.line_to(left, top + ry);
    b.cubic_to(left, top + ry - ky, left + rx - kx, top, left + rx, top);
    b.close();
}
