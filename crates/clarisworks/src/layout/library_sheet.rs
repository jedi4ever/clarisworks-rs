//! A clip-art library's pages (`Document::layout`): a contact sheet. A library is not a
//! printable document (ClarisWorks 5 shows it as a palette, one entry at a time), so the
//! renderers show every entry at its own size, in palette order, left to right in rows on
//! US Letter pages with half-inch margins, each with its name underneath (ADR 0073). An
//! entry larger than the printable area gets a page of its own, sized to hold it.

use crate::layout::placement::{PageLayout, PlacedObject, Placer};
use crate::layout::zone_graph::ZoneGraph;
use crate::{Document, PageSetup, Rect};
use serde::Serialize;
use std::collections::HashSet;

/// Height reserved under an entry for its name.
const LABEL_HEIGHT: f32 = 14.0;
/// Space between entries, across and down.
const GAP: f32 = 18.0;
/// The narrowest cell, so short names fit under small entries.
const MIN_CELL_WIDTH: f32 = 72.0;

/// One entry on the contact sheet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LibrarySheetCell {
    /// Index in [`crate::Library::entries`].
    pub entry: usize,
    /// Where the entry is drawn (what it covers: its bounds and every object in it, moved onto
    /// the page), points from the top-left.
    pub frame: Rect,
    /// Where its name goes, under the entry and as wide as the cell.
    pub label: Rect,
}

/// One page of the contact sheet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibrarySheetPage {
    /// Page width in points (US Letter, or wider for an entry that needs it).
    pub width: f32,
    /// Page height in points.
    pub height: f32,
    /// The entries on the page, in palette order.
    pub cells: Vec<LibrarySheetCell>,
}

/// The contact sheet of `doc`'s library; `None` for a document.
#[must_use]
pub fn library_sheet(doc: &Document) -> Option<Vec<LibrarySheetPage>> {
    let library = doc.library.as_ref()?;
    let graph = ZoneGraph::new(doc);
    let setup = PageSetup::letter();
    let m = setup.margins;
    let (left, top) = (m.left, m.top);
    let (right, bottom) = (setup.width_pt - m.right, setup.height_pt - m.bottom);
    let letter = |cells| LibrarySheetPage {
        width: setup.width_pt,
        height: setup.height_pt,
        cells,
    };
    let mut pages = Vec::new();
    let mut cells: Vec<LibrarySheetCell> = Vec::new();
    let (mut x, mut y, mut row) = (left, top, 0.0f32);
    for (index, entry) in library.entries.iter().enumerate() {
        let (width, height) = size_of(&extent(doc, &graph, index, entry.bounds));
        let cell_width = width.max(MIN_CELL_WIDTH);
        let cell_height = height + LABEL_HEIGHT;
        if cell_width > right - left || cell_height > bottom - top {
            if !cells.is_empty() {
                pages.push(letter(std::mem::take(&mut cells)));
            }
            pages.push(LibrarySheetPage {
                width: setup.width_pt.max(cell_width + m.left + m.right),
                height: setup.height_pt.max(cell_height + m.top + m.bottom),
                cells: vec![cell(index, (left, top), cell_width, (width, height))],
            });
            (x, y, row) = (left, top, 0.0);
            continue;
        }
        if x > left && x + cell_width > right {
            (x, y, row) = (left, y + row + GAP, 0.0);
        }
        if y > top && y + cell_height > bottom {
            pages.push(letter(std::mem::take(&mut cells)));
            (x, y, row) = (left, top, 0.0);
        }
        cells.push(cell(index, (x, y), cell_width, (width, height)));
        x += cell_width + GAP;
        row = row.max(cell_height);
    }
    if !cells.is_empty() || pages.is_empty() {
        pages.push(letter(cells));
    }
    Some(pages)
}

fn size_of(extent: &Rect) -> (f32, f32) {
    (extent.width().max(0.0), extent.height().max(0.0))
}

/// What entry `index` covers where it is stored: its bounds and every object in it (art in
/// a group may reach past the group's bounds: 4 of the 5 "Food Groups" entries).
fn extent(doc: &Document, graph: &ZoneGraph, index: usize, bounds: Rect) -> Rect {
    placed_entry(doc, graph, index, (bounds.left, bounds.top))
        .iter()
        .map(|placed| placed.bounds)
        .fold(bounds, |a, b| Rect {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        })
}

fn cell(entry: usize, at: (f32, f32), cell_width: f32, (width, height): (f32, f32)) -> LibrarySheetCell {
    let left = at.0 + (cell_width - width) / 2.0;
    LibrarySheetCell {
        entry,
        frame: Rect {
            left,
            top: at.1,
            right: left + width,
            bottom: at.1 + height,
        },
        label: Rect {
            left: at.0,
            top: at.1 + height,
            right: at.0 + cell_width,
            bottom: at.1 + height + LABEL_HEIGHT,
        },
    }
}

/// The contact sheet's pages with every entry's objects placed in its cell.
#[must_use]
pub fn library_pages(doc: &Document) -> Option<Vec<PageLayout>> {
    let entries = &doc.library.as_ref()?.entries;
    let sheet = library_sheet(doc)?;
    let graph = ZoneGraph::new(doc);
    let pages = (1u16..)
        .zip(sheet)
        .map(|(number, page)| PageLayout {
            number,
            width: page.width,
            height: page.height,
            objects: page
                .cells
                .iter()
                .flat_map(|c| {
                    // The frame holds the entry's extent; its bounds sit inside it.
                    let bounds = entries[c.entry].bounds;
                    let extent = extent(doc, &graph, c.entry, bounds);
                    let at = (
                        c.frame.left + bounds.left - extent.left,
                        c.frame.top + bounds.top - extent.top,
                    );
                    placed_entry(doc, &graph, c.entry, at)
                })
                .collect(),
        })
        .collect();
    Some(pages)
}

/// Entry `index`'s object and everything it holds, back to front, its top-left corner at `at`.
#[must_use]
pub fn entry_objects(doc: &Document, index: usize, at: (f32, f32)) -> Vec<PlacedObject> {
    placed_entry(doc, &ZoneGraph::new(doc), index, at)
}

fn placed_entry(doc: &Document, graph: &ZoneGraph, index: usize, at: (f32, f32)) -> Vec<PlacedObject> {
    let Some(entry) = doc.library.as_ref().and_then(|l| l.entries.get(index)) else {
        return Vec::new();
    };
    let mut placer = Placer {
        graph,
        origin: (0.0, 0.0),
        page_height: 0.0,
        grid: None,
        placed: vec![],
        active: HashSet::new(),
    };
    placer.place_object(1, &entry.object, (0.0, 0.0), true, 0);
    let shift = (at.0 - entry.bounds.left, at.1 - entry.bounds.top);
    placer
        .placed
        .into_iter()
        .map(|(_, mut placed)| {
            placed.bounds = placed.bounds.translated(shift.0, shift.1);
            placed.offset = (placed.offset.0 + shift.0, placed.offset.1 + shift.1);
            placed
        })
        .collect()
}
