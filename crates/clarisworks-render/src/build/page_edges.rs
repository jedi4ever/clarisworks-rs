//! Objects crossing a drawing's page edge (ADR 0041, 0045): AppleWorks prints each page of the
//! grid clipped to its cell of the canvas (`gS … rC` around every page of the emulator's
//! prints), so an object that reaches into the next cell prints on both pages, each part cut at
//! the edge. Each such item is copied onto the neighbouring pages it reaches, moved by the
//! cell's offset; the page clip (`RenderPage::clip`) then cuts every copy to its cell.

use super::sheet_objects::item_box;
use super::PlacedItem;
use crate::inline_object::translated;
use crate::model::{Rect, RenderItem};
use clarisworks::DrawingGrid;

/// How far (points) an item must reach into a neighbouring cell to be copied there.
const REACH: f32 = 0.5;

/// Copies of `items` (each on its page of the grid, `content` being the page's cell) for the
/// neighbouring pages they reach into. Text is not copied: a text block's box is the room it
/// was laid out in, not the text it holds.
#[must_use]
pub fn edge_copies(items: &[PlacedItem], content: Rect, grid: DrawingGrid) -> Vec<PlacedItem> {
    let (across, down) = (usize::from(grid.across), usize::from(grid.down));
    let mut copies = Vec::new();
    for placed in items {
        if matches!(placed.item, RenderItem::TextBlock(_) | RenderItem::Table(_)) {
            continue;
        }
        let Some(rect) = item_box(&placed.item) else {
            continue;
        };
        let (column, row) = (placed.page % across.max(1), placed.page / across.max(1));
        for (dx, dy) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            let (Some(c), Some(r)) = (column.checked_add_signed(dx), row.checked_add_signed(dy)) else {
                continue;
            };
            if c >= across || r >= down {
                continue;
            }
            #[allow(clippy::cast_precision_loss)] // −1, 0 or 1
            let (sx, sy) = (dx as f32 * grid.cell_width, dy as f32 * grid.cell_height);
            let neighbour = Rect {
                x: content.x + sx,
                y: content.y + sy,
                ..content
            };
            if reaches(rect, neighbour) {
                copies.push(PlacedItem {
                    page: r * across + c,
                    item: translated(&placed.item, -sx, -sy),
                });
            }
        }
    }
    copies
}

/// Whether `rect` overlaps `cell` by more than [`REACH`] both ways.
fn reaches(rect: Rect, cell: Rect) -> bool {
    let width = rect.right().min(cell.right()) - rect.x.max(cell.x);
    let height = rect.bottom().min(cell.bottom()) - rect.y.max(cell.y);
    width > REACH && height > REACH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ShapeGeometry, ShapeItem};

    fn bar(page: usize, y: f32, height: f32) -> PlacedItem {
        PlacedItem {
            page,
            item: RenderItem::Shape(ShapeItem {
                geometry: ShapeGeometry::Rectangle(Rect {
                    x: 50.0,
                    y,
                    width: 100.0,
                    height,
                }),
                fill: None,
                stroke: None,
                stroke_width: 1.0,
                gradient: None,
                fill_pattern: None,
                stroke_pattern: None,
                rotation: None,
            }),
        }
    }

    #[test]
    fn an_object_over_the_bottom_edge_is_copied_onto_the_next_page_down() {
        let content = Rect {
            x: 36.0,
            y: 36.0,
            width: 540.0,
            height: 720.0,
        };
        let grid = DrawingGrid {
            across: 1,
            down: 2,
            cell_width: 540.0,
            cell_height: 720.0,
        };
        // From 700 to 780 on page 1: its last 24 points belong to page 2.
        let copies = edge_copies(
            &[bar(0, 700.0, 80.0), bar(0, 100.0, 50.0), bar(1, 100.0, 50.0)],
            content,
            grid,
        );
        assert_eq!(copies.len(), 1);
        assert_eq!(copies[0].page, 1);
        assert_eq!(item_box(&copies[0].item).map(|r| r.y), Some(-20.0));
    }
}
