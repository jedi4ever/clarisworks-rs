//! Which page an object falls on (libmwaw `ClarisWksStruct::DSET::updateChildPositions`).
//!
//! A zone's objects are laid out on one tall strip of pages, each
//! `page_height` points high. An object belongs to the page holding its
//! bottom edge; an object straddling a break by less than a tenth of a
//! page is pulled onto that page, by less than 1.1 pages onto the page
//! above, and a taller one goes to the page of its top edge.

use crate::layout::zone_graph::{Role, ZoneGraph, MAIN_ZONE};
use crate::{DocumentKind, GraphicsZone, PageSetup, Rect};

/// How far (points) a bottom edge may pass a page break and still count as on it.
const EDGE_SLACK: f32 = 0.001;

/// Page height for the objects of `zone`: its own page record when it
/// lies between half and the whole paper height, else the document's.
#[must_use]
pub fn page_height_for(graph: &ZoneGraph, zone: &GraphicsZone) -> f32 {
    let paper = page_setup(graph).height_pt;
    match zone.page_size {
        Some((_, height)) if height > 0.5 * paper && height < paper => height,
        _ => document_page_height(graph),
    }
}

/// The document's page setup, or the fallback when its record does not validate.
#[must_use]
pub fn page_setup(graph: &ZoneGraph) -> PageSetup {
    graph.doc.page.clone().unwrap_or_else(PageSetup::letter)
}

/// The printable height, or a drawing's master-page height when between
/// half and all of it (corpus: one master record is only 36 points high).
#[must_use]
pub fn document_page_height(graph: &ZoneGraph) -> f32 {
    let text = page_setup(graph).text_height();
    let master = master_page_size(graph).map(|(_, h)| h);
    match master {
        Some(h) if graph.doc.header.kind == DocumentKind::Drawing && h >= 0.5 * text && h <= text => h,
        _ => text,
    }
}

/// The master-page record's size in a drawing (it starts at the origin).
#[must_use]
pub fn master_page_size(graph: &ZoneGraph) -> Option<(f32, f32)> {
    let master = graph.master?;
    let object = graph
        .groups
        .get(&MAIN_ZONE)?
        .objects
        .iter()
        .find(|o| o.linked_zone() == Some(master))?;
    let b = object.bounds;
    (b.left == 0.0 && b.top == 0.0).then_some((b.width(), b.height()))
}

/// Page (1-based; 0 = none) and the vertical shift that brings `bounds`
/// onto it. `None` when the object lies a whole page above the origin.
// Page numbers stay far below u16::MAX for real files; larger ones are clamped.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn page_of(bounds: Rect, page_height: f32) -> Option<(u16, f32)> {
    if page_height <= 0.0 {
        return Some((1, 0.0));
    }
    let mut below = (bounds.bottom / page_height).trunc();
    // A bottom edge on a break belongs to the page above (corpus: short frames filling a
    // page's last points; AppleWorks' stored page count leaves no page for them).
    if below >= 1.0 && bounds.bottom <= below * page_height + EDGE_SLACK {
        below -= 1.0;
    }
    if below < 0.0 {
        return None;
    }
    let mut page = below + 1.0;
    let mut top = bounds.top;
    if page > 1.0 {
        top -= (page - 1.0) * page_height;
        if top < 0.0 {
            if top >= -0.1 * page_height {
                top = 0.0;
            } else if top > -1.1 * page_height {
                top = (top + page_height).max(0.0);
                page -= 1.0;
            } else {
                page = ((bounds.top / page_height).trunc() + 1.0).max(0.0);
                top = if bounds.height() > page_height {
                    0.0
                } else {
                    page_height - bounds.height()
                };
            }
        }
    }
    let shift = top - bounds.top;
    Some((page.min(f32::from(u16::MAX)) as u16, shift))
}

/// Number of pages: the last page holding an object of a body-chain
/// graphics zone, at least 1 (libmwaw `ClarisWksGraph::numPages`).
#[must_use]
pub fn page_count(graph: &ZoneGraph) -> u16 {
    let mut count = 1;
    for (&id, zone) in &graph.groups {
        if graph.role(id) != Role::Main {
            continue;
        }
        let height = page_height_for(graph, zone);
        for object in &zone.objects {
            if let Some((page, _)) = page_of(object.bounds, height) {
                count = count.max(page);
            }
        }
    }
    count
}

/// The page shared by every object of `zone`, if they all share one.
#[must_use]
pub fn common_page(graph: &ZoneGraph, zone: &GraphicsZone) -> Option<u16> {
    let height = page_height_for(graph, zone);
    let mut pages = zone
        .objects
        .iter()
        .map(|o| page_of(o.bounds, height).map(|(p, _)| p));
    let first = pages.next()??;
    pages
        .all(|p| p == Some(first))
        .then_some(first)
        .filter(|&p| p > 0)
}

#[cfg(test)]
mod tests {
    use super::page_of;
    use crate::Rect;

    fn rect(top: f32, bottom: f32) -> Rect {
        Rect {
            left: 0.0,
            top,
            right: 10.0,
            bottom,
        }
    }

    #[test]
    fn assigns_pages_by_the_bottom_edge() {
        assert_eq!(page_of(rect(10.0, 20.0), 100.0), Some((1, 0.0)));
        assert_eq!(page_of(rect(110.0, 120.0), 100.0), Some((2, -100.0)));
        assert_eq!(page_of(rect(95.0, 105.0), 100.0), Some((2, -95.0)));
        assert_eq!(page_of(rect(50.0, 105.0), 100.0), Some((1, 0.0)));
        assert_eq!(page_of(rect(-300.0, -200.0), 100.0), None);
    }

    #[test]
    fn a_bottom_edge_on_a_page_break_stays_on_the_page_above() {
        // A short object filling the last points of page 1 (AppleWorks counts it there).
        assert_eq!(page_of(rect(95.0, 100.0), 100.0), Some((1, 0.0)));
        assert_eq!(page_of(rect(190.0, 200.0), 100.0), Some((2, -100.0)));
        assert_eq!(page_of(rect(0.0, 100.0), 100.0), Some((1, 0.0)));
    }

    #[test]
    fn without_a_page_height_everything_is_on_page_one() {
        assert_eq!(page_of(rect(500.0, 900.0), 0.0), Some((1, 0.0)));
    }
}
