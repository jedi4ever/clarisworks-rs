//! The page grid of a drawing document: AppleWorks prints every page of the grid the
//! `DocInfo` stores (pages across × down), row by row, each page a cell of the text area
//! (paper minus margins) of the drawing's one canvas. Public corpus: all 95 printed
//! drawings print exactly that many pages, empty pages included (slide templates whose
//! pages only show the master page); `Newsletter 3` (2 across) starts its second page's
//! objects at x = 468, the text width. ADR 0041, `docs/format/graphics.md`.

use crate::layout::pages::{document_page_height, page_setup};
use crate::layout::zone_graph::ZoneGraph;
use crate::{DocumentKind, Rect};

/// The grid: cell size in points and the number of cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawingGrid {
    /// Pages across.
    pub across: u16,
    /// Pages down.
    pub down: u16,
    /// Width of a page's cell of the canvas (the text width).
    pub cell_width: f32,
    /// Height of a page's cell of the canvas (the drawing's page height).
    pub cell_height: f32,
}

/// The page grid `doc` prints, when it is a drawing whose `DocInfo` validated.
#[must_use]
pub fn drawing_grid(doc: &crate::Document) -> Option<DrawingGrid> {
    DrawingGrid::of(&ZoneGraph::new(doc))
}

impl DrawingGrid {
    /// The grid of a drawing document whose `DocInfo` validated; `None` otherwise.
    #[must_use]
    pub fn of(graph: &ZoneGraph) -> Option<DrawingGrid> {
        if graph.doc.header.kind != DocumentKind::Drawing {
            return None;
        }
        let setup = page_setup(graph);
        let grid = DrawingGrid {
            across: setup.pages_across?.max(1),
            down: setup.pages_down?.max(1),
            cell_width: setup.text_width(),
            cell_height: document_page_height(graph),
        };
        (grid.cell_width > 0.0 && grid.cell_height > 0.0).then_some(grid)
    }

    /// Number of pages printed.
    #[must_use]
    pub fn page_count(&self) -> u16 {
        self.across.saturating_mul(self.down)
    }

    /// The page (1-based) of the cell holding the centre of `bounds` (canvas points from
    /// the top-left of the first cell), clamped into the grid, and the shift that moves
    /// the object onto that page.
    // Cell indexes are clamped into the u16 grid before the casts.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn page_of(&self, bounds: Rect) -> (u16, (f32, f32)) {
        let cell = |centre: f32, size: f32, count: u16| {
            (centre / size).floor().clamp(0.0, f32::from(count - 1)) as u16
        };
        let column = cell(
            f32::midpoint(bounds.left, bounds.right),
            self.cell_width,
            self.across,
        );
        let row = cell(
            f32::midpoint(bounds.top, bounds.bottom),
            self.cell_height,
            self.down,
        );
        let shift = (
            -f32::from(column) * self.cell_width,
            -f32::from(row) * self.cell_height,
        );
        (row * self.across + column + 1, shift)
    }
}
