//! The page geometry a stored page setup describes, when it is sane.

use super::hooks::PageGeometry;
use crate::model::{PageSize, Rect};
use clarisworks::PageSetup;

/// The largest page side a PDF reader must accept (ISO 32000-1, annex C: 14 400 units).
const MAX_SIDE: f32 = 14_400.0;
/// The body must keep at least this much room inside the margins.
const MIN_CONTENT: f32 = 36.0;

/// Page size and content area from `setup`; `None` when a size is not positive (or too
/// large for PDF), a margin is negative, or the margins leave less than half an inch.
#[must_use]
pub fn geometry_from_setup(setup: &PageSetup) -> Option<PageGeometry> {
    let (width, height) = (setup.width_pt, setup.height_pt);
    let m = setup.margins;
    let side_ok = |v: f32| v.is_finite() && v > 0.0 && v <= MAX_SIDE;
    let margin_ok = |v: f32| v.is_finite() && v >= 0.0;
    if !side_ok(width) || !side_ok(height) || ![m.top, m.left, m.bottom, m.right].into_iter().all(margin_ok) {
        return None;
    }
    let content = Rect {
        x: m.left,
        y: m.top,
        width: width - m.left - m.right,
        height: height - m.top - m.bottom,
    };
    (content.width >= MIN_CONTENT && content.height >= MIN_CONTENT).then_some(PageGeometry {
        size: PageSize { width, height },
        content,
    })
}
