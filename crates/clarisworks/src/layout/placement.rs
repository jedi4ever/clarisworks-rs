//! Page placement for renderers (`Document::layout`): every object of the
//! page-level graphics zones, nested groups flattened, with absolute
//! page coordinates (points from the paper's top-left corner).
//!
//! Facts (ADR 0014, `docs/format/graphics.md`): objects of a zone live on
//! one tall strip of pages (see `pages`); the strip starts at the top-left
//! margin. Objects inside a group are stored relative to the group's
//! top-left corner (corpus: 788 groups fit only that reading, none only
//! the absolute one, 394 sit at the origin). Headers, footers and a
//! drawing's master page are drawn on every page.

use crate::layout::drawing_grid::DrawingGrid;
use crate::layout::pages::{page_count, page_height_for, page_of, page_setup};
use crate::layout::picture_rules::MAX_NESTING;
use crate::layout::zone_graph::ZoneGraph;
use crate::{Document, GraphicObject, ObjectKind, Rect};
use serde::Serialize;
use std::collections::HashSet;

/// One object placed on a page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacedObject {
    /// Bounds in points from the paper's top-left corner.
    pub bounds: Rect,
    /// How far the object was moved from its stored position (apply it to
    /// polygon points and line ends, which are stored like `bounds`).
    pub offset: (f32, f32),
    /// The zone holding the object's record.
    pub zone_id: u16,
    /// The object as stored.
    pub object: GraphicObject,
}

/// One page: paper size and its objects, back to front.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PageLayout {
    /// 1-based page number.
    pub number: u16,
    /// Paper width in points.
    pub width: f32,
    /// Paper height in points.
    pub height: f32,
    /// The page's objects, back to front.
    pub objects: Vec<PlacedObject>,
}

pub(super) struct Placer<'g, 'a> {
    pub(super) graph: &'g ZoneGraph<'a>,
    pub(super) origin: (f32, f32),
    pub(super) page_height: f32,
    /// A drawing's page grid: objects go to the cell holding their centre.
    pub(super) grid: Option<DrawingGrid>,
    /// (page, object) pairs; page 0 means "on every page".
    pub(super) placed: Vec<(u16, PlacedObject)>,
    pub(super) active: HashSet<u16>,
}

impl Placer<'_, '_> {
    /// Places the objects of zone `id`, whose origin sits at `offset` on the strip.
    fn place_zone(&mut self, id: u16, offset: (f32, f32), every_page: bool, depth: usize) {
        if depth > MAX_NESTING || !self.active.insert(id) {
            return;
        }
        let Some(zone) = self.graph.groups.get(&id) else {
            return;
        };
        let header_footer_block = self.graph.is_header_footer(id);
        for object in &zone.objects {
            if !every_page && object.linked_zone().is_some_and(|z| Some(z) == self.graph.master) {
                continue; // placed once for every page (layout_pages)
            }
            let shows_header_footer = object
                .linked_zone()
                .is_some_and(|c| self.graph.is_header_footer(c));
            let repeated = every_page || (!header_footer_block && shows_header_footer);
            self.place_object(id, object, offset, repeated, depth);
        }
        self.active.remove(&id);
    }

    pub(super) fn place_object(
        &mut self,
        zone_id: u16,
        object: &GraphicObject,
        offset: (f32, f32),
        every_page: bool,
        depth: usize,
    ) {
        let strip = object.bounds.translated(offset.0, offset.1);
        let (page, shift) = match self.grid {
            Some(grid) if !every_page => grid.page_of(strip),
            _ => match page_of(strip, self.page_height) {
                Some((page, shift)) => (page, (0.0, shift)),
                None => return,
            },
        };
        let moved = (
            offset.0 + self.origin.0 + shift.0,
            offset.1 + self.origin.1 + shift.1,
        );
        let placed = PlacedObject {
            bounds: object.bounds.translated(moved.0, moved.1),
            offset: moved,
            zone_id,
            object: object.clone(),
        };
        self.placed
            .push((if every_page { 0 } else { page.max(1) }, placed));
        if let ObjectKind::Group { zone_id: inner } = object.kind {
            // QuickDraw moves members by the group's corner on whole points (ADR 0077).
            let corner = (strip.left.floor(), strip.top.floor());
            self.place_zone(inner, corner, every_page, depth + 1);
        }
    }
}

/// The objects of graphics zone `zone_id`, nested groups flattened, in the zone's own
/// coordinates (no margin, no page split), back to front.
#[must_use]
pub fn zone_objects(doc: &Document, zone_id: u16) -> Vec<PlacedObject> {
    let graph = ZoneGraph::new(doc);
    let mut placer = Placer {
        graph: &graph,
        origin: (0.0, 0.0),
        page_height: f32::INFINITY,
        grid: None,
        placed: vec![],
        active: HashSet::new(),
    };
    placer.place_zone(zone_id, (0.0, 0.0), true, 0);
    placer.placed.into_iter().map(|(_, placed)| placed).collect()
}

/// Whether `doc` is a spreadsheet the renderer prints with its saved settings: its objects lie
/// on one strip from A1, and the printed pages the cells fill decide where they print
/// (`sheet_objects`, ADR 0062), not the document's page height.
fn sheet_strip(doc: &Document) -> bool {
    doc.header.kind == crate::DocumentKind::Spreadsheet
        && doc.main_spreadsheet().is_some_and(|sheet| sheet.print.is_some())
}

/// Lays out every page of `doc`.
#[must_use]
pub fn layout_pages(doc: &Document) -> Vec<PageLayout> {
    if let Some(slides) = crate::layout::slides::slide_pages(doc) {
        return slides;
    }
    if let Some(sheet) = crate::layout::library_sheet::library_pages(doc) {
        return sheet;
    }
    let graph = ZoneGraph::new(doc);
    let setup = page_setup(&graph);
    let mut placer = Placer {
        graph: &graph,
        origin: (setup.margins.left, setup.margins.top),
        page_height: 0.0,
        grid: DrawingGrid::of(&graph),
        placed: vec![],
        active: HashSet::new(),
    };
    if let Some(master) = graph.master {
        placer.page_height = f32::INFINITY;
        placer.place_zone(master, (0.0, 0.0), true, 0);
    }
    let cell_zones = crate::layout::table_cells::table_cell_zones(doc);
    for &root in graph.roots.iter().filter(|root| !cell_zones.contains(root)) {
        if let Some(zone) = graph.groups.get(&root) {
            placer.page_height = if sheet_strip(doc) {
                f32::INFINITY
            } else {
                page_height_for(&graph, zone)
            };
            placer.place_zone(root, (0.0, 0.0), false, 0);
        }
    }
    let last = placer.placed.iter().map(|(page, _)| *page).max().unwrap_or(1);
    let count = match placer.grid {
        Some(grid) => grid.page_count(),
        None => page_count(&graph).max(last).max(1),
    };
    let (width, height) = setup.paper_size();
    let mut pages: Vec<PageLayout> = (1..=count)
        .map(|number| PageLayout {
            number,
            width,
            height,
            objects: vec![],
        })
        .collect();
    for (page, placed) in placer.placed {
        if page == 0 {
            for target in &mut pages {
                target.objects.push(placed.clone());
            }
        } else if let Some(target) = pages.get_mut(usize::from(page - 1)) {
            target.objects.push(placed);
        }
    }
    pages
}
