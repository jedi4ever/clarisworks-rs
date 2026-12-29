//! Links and bookmarks in the PDF (ADR 0028): a link annotation over each line's run of
//! linked segments, a named destination per bookmark, and the bookmarks as the outline.
//!
//! A bookmark's destination is the top-left of the first segment carrying it. A link goes to
//! an allowed URL (a URI action) or to a bookmark's named destination; links whose bookmark
//! is not laid out are left out.

use crate::links::{bookmark_anchor, LinkTable, LinkTarget};
use crate::model::{RenderItem, RenderPage, TextBlock, TextLine};
use krilla::action::{Action, LinkAction};
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::destination::{NamedDestination, XyzDestination};
use krilla::geom::{Point, Rect};
use krilla::outline::{Outline, OutlineNode};
use std::collections::BTreeMap;

/// Where text starts above its baseline, as a share of the font size (the annotation
/// covers the line from there down to the descenders).
const ASCENT: f32 = 0.8;
const DESCENT: f32 = 0.25;

/// Bookmark destinations by mark index: (page index, x, y of the text's top).
pub type Destinations = BTreeMap<u32, (usize, f32, f32)>;

fn blocks(page: &RenderPage) -> impl Iterator<Item = &TextBlock> {
    page.items.iter().flat_map(|item| match item {
        RenderItem::TextBlock(block) => vec![block],
        RenderItem::Table(table) => table.cells.iter().collect(),
        _ => Vec::new(),
    })
}

fn lines(page: &RenderPage) -> impl Iterator<Item = &TextLine> {
    blocks(page).flat_map(|block| &block.lines)
}

/// The first place each bookmark shows.
#[must_use]
pub fn destinations(pages: &[RenderPage]) -> Destinations {
    let mut found = Destinations::new();
    for (index, page) in pages.iter().enumerate() {
        for line in lines(page) {
            for segment in &line.segments {
                if let Some(mark) = segment.style.bookmark {
                    let top = line.baseline - segment.style.size * ASCENT;
                    found.entry(mark).or_insert((index, segment.x, top.max(0.0)));
                }
            }
        }
    }
    found
}

/// The named destination of bookmark `mark` at `place`.
#[must_use]
pub fn destination(mark: u32, (page, x, y): (usize, f32, f32)) -> NamedDestination {
    NamedDestination::new(
        bookmark_anchor(mark),
        XyzDestination::new(page, Point::from_xy(x, y)),
    )
}

/// The link annotations of `page`: one per line and run of segments with the same link.
#[must_use]
pub fn annotations(page: &RenderPage, table: &LinkTable, found: &Destinations) -> Vec<Annotation> {
    let mut out = Vec::new();
    for line in lines(page) {
        let mut current: Option<(u32, f32, f32, f32)> = None;
        let segments = line.segments.iter().map(Some).chain([None]);
        for segment in segments {
            let link = segment.and_then(|s| s.style.link);
            if let Some((mark, left, right, size)) = current {
                match (segment, link) {
                    (Some(s), Some(next)) if next == mark => {
                        current = Some((mark, left, s.x + s.width, size.max(s.style.size)));
                        continue;
                    }
                    _ => out.extend(annotation(mark, left, right, line.baseline, size, table, found)),
                }
            }
            current = segment
                .zip(link)
                .map(|(s, mark)| (mark, s.x, s.x + s.width, s.style.size));
        }
    }
    out
}

fn annotation(
    mark: u32,
    left: f32,
    right: f32,
    baseline: f32,
    size: f32,
    table: &LinkTable,
    found: &Destinations,
) -> Option<Annotation> {
    let target = match table.target(mark)? {
        LinkTarget::Url(url) => Target::Action(Action::Link(LinkAction::new(url.clone()))),
        LinkTarget::Bookmark(bookmark) => {
            Target::Destination(destination(*bookmark, *found.get(bookmark)?).into())
        }
    };
    let rect = Rect::from_ltrb(left, baseline - size * ASCENT, right, baseline + size * DESCENT)?;
    let alt = table
        .name(mark)
        .filter(|name| !name.is_empty())
        .map(str::to_string);
    Some(Annotation::new_link(LinkAnnotation::new(rect, target), alt))
}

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
