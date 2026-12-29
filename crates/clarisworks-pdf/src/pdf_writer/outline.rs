//! The PDF outline (ADR 0028): the bookmarks in page order; without bookmarks, the body's
//! headings (the Markdown writer's heading detection), nested by level.

use super::links::Destinations;
use crate::links::LinkTable;
use crate::markdown_writer::outline::HeadingEntry;
use krilla::destination::XyzDestination;
use krilla::geom::Point;
use krilla::outline::{Outline, OutlineNode};

/// The bookmarks in page order as the document outline; `None` when there are none.
#[must_use]
pub fn outline(table: &LinkTable, found: &Destinations) -> Option<Outline> {
    let mut entries: Vec<(&u32, &(usize, f32, f32))> = found.iter().collect();
    entries.sort_by(|a, b| {
        (a.1 .0, a.1 .2, a.1 .1)
            .partial_cmp(&(b.1 .0, b.1 .2, b.1 .1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut outline = Outline::new();
    let mut any = false;
    for (&mark, &(page, x, y)) in entries {
        let name = table
            .name(mark)
            .filter(|n| !n.is_empty())
            .map_or_else(|| format!("Bookmark {}", mark + 1), str::to_string);
        outline.push_child(OutlineNode::new(
            name,
            XyzDestination::new(page, Point::from_xy(x, y)),
        ));
        any = true;
    }
    any.then_some(outline)
}

/// The headings as a nested outline (a heading holds the deeper ones after it); entries on
/// pages past `page_count` are left out. `None` when there are none.
#[must_use]
pub fn heading_outline(headings: &[HeadingEntry], page_count: usize) -> Option<Outline> {
    let mut roots: Vec<OutlineNode> = Vec::new();
    let mut open: Vec<(u8, OutlineNode)> = Vec::new();
    let close = |open: &mut Vec<(u8, OutlineNode)>, roots: &mut Vec<OutlineNode>| {
        let (_, node) = open.pop().expect("an open heading");
        match open.last_mut() {
            Some((_, parent)) => parent.push_child(node),
            None => roots.push(node),
        }
    };
    for heading in headings.iter().filter(|h| h.page < page_count) {
        while open.last().is_some_and(|(level, _)| *level >= heading.level) {
            close(&mut open, &mut roots);
        }
        // Whole points: exact in f32.
        #[allow(clippy::cast_precision_loss)]
        let point = Point::from_xy(0.0, heading.top as f32);
        let node = OutlineNode::new(heading.title.clone(), XyzDestination::new(heading.page, point));
        open.push((heading.level, node.with_open(true)));
    }
    while !open.is_empty() {
        close(&mut open, &mut roots);
    }
    if roots.is_empty() {
        return None;
    }
    let mut outline = Outline::new();
    for node in roots {
        outline.push_child(node);
    }
    Some(outline)
}
