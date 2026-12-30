//! Drawn objects of a spreadsheet document (charts, text boxes, pictures, shapes over the
//! cells) on the printed page that shows their place in the sheet.
//!
//! The graphics layout places them from the content area's top-left corner, which is cell
//! A1's corner. AppleWorks prints the sheet in pages of column bands and row chunks and
//! draws each object with the cells around it, after them (emulator prints: the public
//! Mortgage Analyzer's chart and help box, right of the cells, print on page 2 at their
//! offset from that band's first column), and its print area reaches as far as the objects.

use super::hooks::PageGeometry;
use super::table_grid::printed_table_grid;
use super::table_layout::grid_layout;
use super::PlacedItem;
use crate::inline_object::translated;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem, ShapeGeometry};
use clarisworks::{Document, Encoding};

/// One printed page of a sheet: which part of the sheet it shows (`sheet`, points from A1)
/// and where those cells start on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetPage {
    /// The page index.
    pub page: usize,
    /// The shown part of the sheet, from A1's corner.
    pub sheet: Rect,
    /// Where the shown part's top-left cell starts on the page.
    pub cells: (f32, f32),
}

/// The rectangle an item covers (lines and polylines by their points).
#[must_use]
pub fn item_box(item: &RenderItem) -> Option<Rect> {
    let points = |points: &[(f32, f32)]| {
        let xs = points.iter().map(|p| p.0);
        let ys = points.iter().map(|p| p.1);
        let (x, y) = (
            xs.clone().fold(f32::MAX, f32::min),
            ys.clone().fold(f32::MAX, f32::min),
        );
        let (right, bottom) = (xs.fold(f32::MIN, f32::max), ys.fold(f32::MIN, f32::max));
        (x <= right).then_some(Rect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    };
    match item {
        RenderItem::TextBlock(block) => Some(block.rect),
        RenderItem::Image(image) => Some(image.rect),
        RenderItem::Table(table) => Some(table.rect),
        RenderItem::Shape(shape) => match &shape.geometry {
            ShapeGeometry::Line { from, to } => points(&[*from, *to]),
            ShapeGeometry::Rectangle(r)
            | ShapeGeometry::Oval(r)
            | ShapeGeometry::RoundRect { rect: r, .. } => Some(*r),
            ShapeGeometry::Polyline { points: p, .. } => points(p),
        },
    }
}

/// How far right and down the first page's objects reach, in points from `origin` (A1).
#[must_use]
pub fn objects_extent(items: &[PlacedItem], origin: (f32, f32)) -> Option<(f32, f32)> {
    items
        .iter()
        .filter(|placed| placed.page == 0)
        .filter_map(|placed| item_box(&placed.item))
        .map(|rect| (rect.right() - origin.0, rect.bottom() - origin.1))
        .reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)))
}

/// The first page's objects moved onto the page whose part of the sheet holds their top-left
/// corner. Objects on later pages stay where they are, and so do objects outside every page.
/// With a saved print range `range_width` points wide, objects whose centre lies right of it
/// are left out, as AppleWorks does (public `Home Budget`: its two pies, starting in column E
/// of the range A–E and reaching far past it, never print).
#[must_use]
pub fn place_on_pages(
    items: Vec<PlacedItem>,
    pages: &[SheetPage],
    origin: (f32, f32),
    range_width: Option<f32>,
) -> Vec<PlacedItem> {
    items
        .into_iter()
        .filter_map(|placed| {
            let Some(rect) = item_box(&placed.item) else {
                return Some(placed);
            };
            let x = (rect.x - origin.0).max(0.0);
            if range_width.is_some_and(|width| x + rect.width / 2.0 >= width) {
                return None;
            }
            if placed.page != 0 {
                return Some(placed);
            }
            let y = (rect.y - origin.1).max(0.0);
            let inside = |page: &&SheetPage| {
                let s = page.sheet;
                x >= s.x && x < s.right().max(s.x + 0.01) && y >= s.y && y < s.bottom().max(s.y + 0.01)
            };
            match pages.iter().find(inside) {
                Some(page) => Some(PlacedItem {
                    page: page.page,
                    item: translated(
                        &placed.item,
                        page.cells.0 - page.sheet.x - origin.0,
                        page.cells.1 - page.sheet.y - origin.1,
                    ),
                }),
                None => Some(placed),
            }
        })
        .collect()
}

/// The document's table items (`hooks::table_items`): a printed spreadsheet takes the drawn
/// objects out of `placed` and puts them after its cells, on their pages.
#[must_use]
pub fn table_with_objects(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
    placed: &mut Vec<PlacedItem>,
) -> Vec<PlacedItem> {
    if let Some(items) = super::db_items::database_items(doc, encoding, page, measure) {
        return items; // a database with layouts prints its current layout (ADR 0044)
    }
    let origin = (page.content.x, page.content.y);
    let Some(grid) = printed_table_grid(doc, encoding, objects_extent(placed, origin)) else {
        return Vec::new();
    };
    let (mut items, pages) = grid_layout(&grid, page.content, 0, measure);
    if grid.print.is_some() {
        let ranged = doc
            .spreadsheets
            .iter()
            .find(|sheet| sheet.zone_id == 1)
            .and_then(|sheet| sheet.print.as_ref())
            .is_some_and(|print| print.range.is_some());
        let range_width = ranged.then(|| grid.column_widths.iter().sum::<f32>());
        items.extend(place_on_pages(
            std::mem::take(placed),
            &pages,
            origin,
            range_width,
        ));
    }
    items
}

#[cfg(test)]
#[path = "sheet_objects_test.rs"]
mod tests;
