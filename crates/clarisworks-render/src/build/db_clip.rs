//! An object that reaches across layout parts prints in every part it overlaps, cut to
//! that part's band (AppleWorks clips each printed part to its rectangle: public
//! `Membership Database`'s gradient backdrop shows in the header and behind every record;
//! `Sales Report`'s column rules run through the header and each record row). Lines and
//! rectangles are cut here; other objects print once, in the part holding their top.

use crate::model::RenderItem;
use crate::shape_model::{ShapeGeometry, ShapeItem};

/// Whether `item` can be cut to a band.
pub fn can_cut(item: &RenderItem) -> bool {
    matches!(
        item,
        RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Line { .. } | ShapeGeometry::Rectangle(_),
            rotation: None,
            ..
        })
    )
}

/// The parts of `item` between page heights `top` and `bottom`: a line cut to that span, a
/// rectangle's fill cut to it plus the parts of its border inside it.
pub fn cut(item: &RenderItem, top: f32, bottom: f32) -> Vec<RenderItem> {
    let RenderItem::Shape(shape) = item else {
        return Vec::new();
    };
    match shape.geometry {
        ShapeGeometry::Line { from, to } => cut_line(shape, from, to, top, bottom).into_iter().collect(),
        ShapeGeometry::Rectangle(rect) => {
            let (y0, y1) = (rect.y.max(top), (rect.y + rect.height).min(bottom));
            if y1 <= y0 {
                return Vec::new();
            }
            let mut fill = shape.clone();
            fill.stroke = None;
            fill.stroke_pattern = None;
            fill.geometry = ShapeGeometry::Rectangle(crate::model::Rect {
                y: y0,
                height: y1 - y0,
                ..rect
            });
            let mut items = vec![RenderItem::Shape(fill)];
            let (left, right, low) = (rect.x, rect.x + rect.width, rect.y + rect.height);
            let edges = [
                ((left, rect.y), (right, rect.y)),
                ((left, low), (right, low)),
                ((left, rect.y), (left, low)),
                ((right, rect.y), (right, low)),
            ];
            let mut border = shape.clone();
            border.fill = None;
            border.gradient = None;
            border.fill_pattern = None;
            items.extend(
                edges
                    .iter()
                    .filter_map(|&(a, b)| cut_line(&border, a, b, top, bottom)),
            );
            items
        }
        _ => Vec::new(),
    }
}

/// The piece of the line from `from` to `to` between heights `top` and `bottom`, drawn
/// with `shape`'s paint; `None` when no piece lies there.
fn cut_line(
    shape: &ShapeItem,
    from: (f32, f32),
    to: (f32, f32),
    top: f32,
    bottom: f32,
) -> Option<RenderItem> {
    shape.stroke?;
    let (dy, dx) = (to.1 - from.1, to.0 - from.0);
    if dy.abs() < f32::EPSILON {
        return (from.1 >= top && from.1 <= bottom).then(|| line(shape, from, to));
    }
    let at = |t: f32| (from.0 + dx * t, (from.1 + dy * t).clamp(top, bottom));
    let (t0, t1) = ((top - from.1) / dy, (bottom - from.1) / dy);
    let (start, end) = (t0.min(t1).max(0.0), t0.max(t1).min(1.0));
    (end > start).then(|| line(shape, at(start), at(end)))
}

fn line(shape: &ShapeItem, from: (f32, f32), to: (f32, f32)) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Line { from, to },
        fill: None,
        gradient: None,
        fill_pattern: None,
        ..shape.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Rect;
    use crate::style::Rgb;

    fn shape(geometry: ShapeGeometry) -> RenderItem {
        RenderItem::Shape(ShapeItem {
            geometry,
            fill: Some(Rgb::WHITE),
            stroke: Some(Rgb::BLACK),
            stroke_width: 1.0,
            gradient: None,
            fill_pattern: None,
            stroke_pattern: None,
            rotation: None,
        })
    }

    #[test]
    fn cuts_a_vertical_line_to_the_band() {
        let rule = shape(ShapeGeometry::Line {
            from: (10.0, 0.0),
            to: (10.0, 100.0),
        });
        let pieces = cut(&rule, 40.0, 60.0);
        let RenderItem::Shape(piece) = &pieces[0] else {
            panic!()
        };
        assert_eq!(
            piece.geometry,
            ShapeGeometry::Line {
                from: (10.0, 40.0),
                to: (10.0, 60.0)
            }
        );
        assert_eq!(cut(&rule, 120.0, 130.0).len(), 0);
    }

    #[test]
    fn cuts_a_rectangle_into_its_fill_and_the_border_inside_the_band() {
        let backdrop = shape(ShapeGeometry::Rectangle(Rect {
            x: 0.0,
            y: 0.0,
            width: 50.0,
            height: 100.0,
        }));
        // The band holds the bottom edge but not the top: fill, bottom, left and right.
        let pieces = cut(&backdrop, 60.0, 120.0);
        assert_eq!(pieces.len(), 4);
        let RenderItem::Shape(fill) = &pieces[0] else {
            panic!()
        };
        assert_eq!(
            (fill.stroke, fill.geometry.clone()),
            (
                None,
                ShapeGeometry::Rectangle(Rect {
                    x: 0.0,
                    y: 60.0,
                    width: 50.0,
                    height: 40.0,
                })
            )
        );
    }
}
