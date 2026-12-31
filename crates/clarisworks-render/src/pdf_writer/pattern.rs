//! Two-colour QuickDraw patterns as PDF tiling patterns, and shape rotation as a transform.

use super::text::fill;
use crate::model::{PatternFill, Rotation, PATTERN_TILE};
use krilla::geom::{PathBuilder, Rect, Transform};
use krilla::paint::{Paint, Pattern};
use krilla::surface::Surface;

/// The paint that tiles `pattern` over whatever it fills or strokes, its first tile at
/// `origin` (the shape's corner, `ShapeItem::pattern_origin`; krilla writes equal tiles once).
pub fn pattern_paint(surface: &mut Surface, pattern: &PatternFill, origin: (f32, f32)) -> Paint {
    let mut builder = surface.stream_builder();
    let mut tile = builder.surface();
    let mut background = PathBuilder::new();
    if let Some(rect) = Rect::from_xywh(0.0, 0.0, PATTERN_TILE, PATTERN_TILE) {
        background.push_rect(rect);
    }
    if let Some(path) = background.finish() {
        tile.set_fill(Some(fill(pattern.background)));
        tile.draw_path(&path);
    }
    let mut foreground = PathBuilder::new();
    for (x, y, width) in pattern.foreground_runs() {
        if let Some(rect) = Rect::from_xywh(f32::from(x), f32::from(y), f32::from(width), 1.0) {
            foreground.push_rect(rect);
        }
    }
    if let Some(path) = foreground.finish() {
        tile.set_fill(Some(fill(pattern.foreground)));
        tile.draw_path(&path);
    }
    tile.finish();
    Pattern {
        stream: builder.finish(),
        transform: Transform::from_translate(origin.0, origin.1),
        width: PATTERN_TILE,
        height: PATTERN_TILE,
    }
    .into()
}

/// The transform that draws a shape turned by `rotation`.
pub fn rotation_transform(rotation: &Rotation) -> Transform {
    let m = rotation.matrix();
    Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5])
}
