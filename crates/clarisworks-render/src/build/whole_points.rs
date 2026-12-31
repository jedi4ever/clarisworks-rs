//! AppleWorks draws a database layout's objects at whole points: every edge of the stored
//! fixed-point bounds is truncated on its own (QuickDraw rectangles), so a field at
//! 16.012–231.734 fills 16–231 and its value starts at 16. Evidence: the `x y w h rF`
//! rectangles of the public database prints against the layouts' bounds (ADR 0075): truncation
//! matches 32 of 32 objects across and 30 down in `Medical CW2DBase`, 36 and 35 in `Carnet
//! d'adresses`, 24 and 24 in `Namen und Adressen` and `Name & Address`; rounding matches 7 to
//! 18.

use clarisworks::{PlacedObject, Rect};

/// `placed` with its bounds truncated to whole points and moved by `dx`, `dy`; the offset
/// (for line ends and polygon points) moves with the bounds' top-left corner.
#[must_use]
pub fn moved_whole(placed: &PlacedObject, dx: f32, dy: f32) -> PlacedObject {
    let stored = placed.bounds;
    let whole = Rect {
        left: stored.left.floor(),
        top: stored.top.floor(),
        right: stored.right.floor(),
        bottom: stored.bottom.floor(),
    };
    PlacedObject {
        bounds: whole.translated(dx, dy),
        offset: (
            placed.offset.0 + dx + whole.left - stored.left,
            placed.offset.1 + dy + whole.top - stored.top,
        ),
        ..placed.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clarisworks::{FillKind, GraphicObject, GraphicStyle, ObjectKind, Wrap};

    fn placed(bounds: Rect) -> PlacedObject {
        let style = GraphicStyle {
            line_width: 1.0,
            line_color_index: 1,
            fill_color_index: 0,
            line_color: None,
            fill_color: None,
            line_pattern: 2,
            fill_pattern: 1,
            fill_kind: FillKind::Pattern,
            wrap: Wrap::None,
            wrap_gutter: None,
            arrows: (false, false),
        };
        let object = GraphicObject {
            offset: 0,
            bounds,
            kind: ObjectKind::Rectangle,
            z_order: 0,
            page: Some(1),
            style,
            rotation: 0,
            zone_type: 0,
            ordering: 0,
        };
        PlacedObject {
            bounds,
            offset: (0.0, 0.0),
            zone_id: 2,
            object,
        }
    }

    #[test]
    fn truncates_each_edge_then_moves() {
        let object = placed(Rect {
            left: 27.344,
            top: 16.168,
            right: 70.148,
            bottom: 28.168,
        });
        let moved = moved_whole(&object, 18.0, 100.0);
        assert_eq!(
            (
                moved.bounds.left,
                moved.bounds.top,
                moved.bounds.right,
                moved.bounds.bottom
            ),
            (45.0, 116.0, 88.0, 128.0)
        );
        assert!((moved.offset.0 - 17.656).abs() < 1e-3 && (moved.offset.1 - 99.832).abs() < 1e-3);
    }

    #[test]
    fn whole_bounds_only_move() {
        let object = placed(Rect {
            left: 10.0,
            top: 20.0,
            right: 30.0,
            bottom: 40.0,
        });
        let moved = moved_whole(&object, 1.0, 2.0);
        assert_eq!((moved.bounds.left, moved.bounds.bottom), (11.0, 42.0));
        assert_eq!(moved.offset, (1.0, 2.0));
    }
}
