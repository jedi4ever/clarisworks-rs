# 0041. A drawing prints its page grid, each page a cell of the canvas

Status: accepted (2026-12-30)

## Context

A drawing document's objects lie on one canvas. We paginated it like a word-processing
document's graphics: one tall strip of pages, an object on the page of its bottom edge
(libmwaw `DSET::updateChildPositions`), as many pages as the lowest object needs. AppleWorks 6
printed the public corpus in the emulator (ADR 0031) differently:

| | public drawings (95) |
|---|---|
| AppleWorks's page count = `DocInfo` pages across × down | 95 |
| our page count = AppleWorks's (strip rule) | 68 |
| AppleWorks printed more (slide templates whose later pages only show the master page; `Newsletter 3`, 2 across) | 24 |
| we printed more (crop marks a few points past the page edge; text overflowing a linked chain) | 3 |

`Newsletter 3` (2 across × 1 down, 612 × 792 pt, 72 pt margins) stores the right page's
objects from x = 468, the text width; its second printed page shows them. In `Job
Application` (1 × 2) a text frame from 609 to 721 points crosses the 720-point break:
AppleWorks prints it on page 1 and its last point again at the top of page 2, clipped to the
text area (`gS 22 24 540 720 rC` on every page); the canvas is shown through each page.

AppleWorks also prints a drawing's header and footer where their frames are stored on the
master page (inside the text area: `Function Lesson` footer at 711 pt), not in the margins.

## Decision

For a drawing whose `DocInfo` validated (`DrawingGrid`, `layout/drawing_grid.rs`):

1. The printed pages are the grid's cells, across then down; each cell is the text area
   (paper minus margins) wide and the drawing's page height (master-page rule unchanged)
   high. Every cell is printed, empty ones too.
2. An object goes to the cell holding its centre (clamped into the grid) and is moved by
   that cell's offset. Objects are not repeated on the other cells they cross, and nothing
   is clipped (the render model has no page clip; straddling objects are rare: 1 crossing
   more than a point in the public corpus).
3. Nothing past the grid is printed: text that overflows the last frame of a linked chain
   is dropped, as AppleWorks drops it.
4. The header and footer are laid out in their stored frames (`build/drawing_running.rs`).
5. Frames paint their stored fill and border behind what they show (drawings only: other
   kinds store opaque white fills AppleWorks does not paint), and text frames turn by their
   rotation word like shapes (`docs/format/graphics.md`).

Word-processing, spreadsheet and database documents keep the strip rule.

## Consequences

- Public drawings with AppleWorks's page count 68 → 95 of 95, mean layout 0.158 → 0.084
  (with the drawing fixes of the same branch, step by step in
  `docs/learnings/print-comparison.md`); scored pages 119 → 185 (the new pages are mostly
  slide pages that differ only by the printed date).
- Pages across then down is not verified: no public file has both more than one page across
  and down; the private set has no drawings.
- Objects crossing a page edge are drawn whole on one page (AppleWorks clips them onto both).
  Superseded by ADR 0045: pages are cut to their cell and such objects print on both pages.
