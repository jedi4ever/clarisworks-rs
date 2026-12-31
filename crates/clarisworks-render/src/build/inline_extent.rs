//! The box an inline graphic takes in its line (ADR 0061).

use clarisworks::{GraphicObject, GraphicsZone, Rect};

/// The box AppleWorks lays an inline graphic out in (ADR 0061, synthetic documents): from the
/// zone's origin to its stored size, grown to hold every object with its pen (half the pen
/// width, whole points, outside the bounds); an oval at (1, 1)-(11, 11) with a 1-point pen in a
/// zone stored 11 x 11 stands 12 points tall. A zone without a stored size: the objects' union.
pub fn extent(zone: &GraphicsZone) -> Option<Rect> {
    let union = zone.objects.iter().map(|o| o.bounds).reduce(|a, b| Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    })?;
    let Some((width, height)) = zone.page_size else {
        return Some(union);
    };
    let inked = |o: &GraphicObject, edge: f32| {
        edge + if o.style.has_line() {
            (o.style.line_width / 2.0).ceil()
        } else {
            0.0
        }
    };
    let reach = |edge: fn(&Rect) -> f32| {
        zone.objects
            .iter()
            .map(|o| inked(o, edge(&o.bounds)))
            .fold(0.0, f32::max)
    };
    Some(Rect {
        left: 0.0,
        top: 0.0,
        right: width.max(reach(|b| b.right)),
        bottom: height.max(reach(|b| b.bottom)),
    })
}
