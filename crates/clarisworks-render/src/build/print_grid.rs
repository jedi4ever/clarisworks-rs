//! Where AppleWorks prints an object (ADR 0077): QuickDraw draws on whole points, so every
//! edge and vertex is truncated to the whole point at or before it; the pen then sits on
//! that outline as `print_pen` describes.
//!
//! Evidence: the synthetic drawings `ds_frac_*` (`tools/emulator/draw_style_specs.py`) put a
//! rectangle, an oval and a picture at 100, 100.25, 100.5 and 100.75 points; AppleWorks 6
//! printed all four the same: the pen-1 rectangle `[100, 120, 200, 170]` as `99.5 119.5 100
//! 50 rS`, the pen-3 one at `[250, …]` as `249.5 119.5 100 50 rS`, the pen-2 oval centred on
//! its whole-point box, the picture's image at `[64 0 0 66 100 200]`. Public drawings agree
//! (`One-Fold BW`: a frame stored at 399.75 prints at 399; `Flyer 5`: squares 1 point up and
//! left of their half-point bounds).

use crate::model::Rect;
use clarisworks::{Document, DocumentKind, PlacedObject, Point};

/// Whether `doc`'s placed objects print on whole points here: every kind but databases,
/// whose layouts print through their own parts (`db_items`, unmeasured), and clip-art
/// libraries, which AppleWorks shows but does not print as pages.
#[must_use]
pub fn applies(doc: &Document) -> bool {
    doc.header.kind != DocumentKind::Database && doc.library.is_none()
}

/// The object's bounds on whole points, as AppleWorks prints them.
#[must_use]
pub fn printed_rect(placed: &PlacedObject) -> Rect {
    let b = placed.bounds;
    let (left, top) = (b.left.floor(), b.top.floor());
    Rect {
        x: left,
        y: top,
        width: b.right.floor() - left,
        height: b.bottom.floor() - top,
    }
}

/// A stored point of the object (line end, polygon vertex) on the page, on whole points.
#[must_use]
pub fn printed_point(placed: &PlacedObject, point: Point) -> (f32, f32) {
    (
        (point.x + placed.offset.0).floor(),
        (point.y + placed.offset.1).floor(),
    )
}

/// A stored point on the page: on whole points when `printed`, else where it is stored.
#[must_use]
pub fn placed_point(placed: &PlacedObject, point: Point, printed: bool) -> (f32, f32) {
    if printed {
        printed_point(placed, point)
    } else {
        (point.x + placed.offset.0, point.y + placed.offset.1)
    }
}

pub use super::print_pen::{as_printed, pen_shift};
