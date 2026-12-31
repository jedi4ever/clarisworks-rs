# 0077. Drawn objects on QuickDraw's whole points; patterns, masters and text-box fills

Status: accepted (2026-12-31). Builds on [ADR 0030](0030-patterns-rotation-pdf-pictures-cell-wrap-and-faces.md)
(pattern tiles), [ADR 0041](0041-drawing-page-grid.md) (drawing pages) and the print
comparison of `docs/learnings/print-comparison.md`.

## Context

After ADR 0041/0045 the public drawings printed the right pages (95 of 95) and words (0.985);
their layout difference (0.052) was ink placement. A graphics-only ranking of every public
page (`gfx` score: darkness difference on a 2-point grid with AppleWorks's words masked) and
the PostScript AppleWorks prints showed the causes, largest first:

1. **Coordinates.** AppleWorks prints every object on whole points: QuickDraw truncates each
   edge, vertex and group offset to the whole point at or before it and hangs the pen on that
   outline (an odd pen half a point up and left). We drew the stored fractional bounds, half
   or one point off on most framed objects (838 of the 840 stroked rectangles matched between
   both prints of the public drawings were more than 0.2 points off, in 47 documents).
2. **Pattern phase and opacity.** We aligned pattern tiles to the page; AppleWorks prints a
   patterned area as an image of the shape's box whose first pixel is the pattern's first.
   Viewers anti-alias every tile on its own, so a patterned shape let the page show through
   as a grid of seams.
3. **Lines.** QuickDraw's pen is a square: a line covers the hull its pen sweeps from end to
   end (half a pen past each end), not a butt-capped stroke; a rounded rectangle's border
   runs at the corner radius less half the pen.
4. **Master pages.** A drawing's master page was placed once by the grid and once per page.
5. **Text boxes in word processing.** Free-standing text boxes printed no fill or border
   (only drawings painted frames).

Each rule was checked on documents the emulator's AppleWorks 6 made and printed with one
property varied (`tools/emulator/draw_style_specs.py`, run through
`guest/wrap-shapes-documents.applescript`, which now also sets any property by its term):

- `ds_frac_*`: rectangles (pens 1, 3), an oval (pen 2) and a picture at 100, 100.25, 100.5 and
  100.75 points printed identically: `99.5 119.5 100 50 rS` for the pen-1 frame of
  `[100, 120, 200, 170]`, the picture's image at `[64 0 0 66 100 200]`.
- `ds_lines`: level lines of pens 1, 3, 6 from 100 to 300 print as `201 99 119.5 @c`,
  `203 98 159.5 @c`, `206 97 200 @c`; slanted ones as the hexagon of both pen squares
  (`347 183 -6 6 453 207 6 347 177 @a`); rounded rectangles stroke at `9.5 @s` (radius 10,
  pen 1) and `8.5 @s` (pen 3).
- `ds_pat_phase`: checkerboard and diagonal fills at x offsets 0, 3 and 5 from a multiple of 8
  each start at their own corner.
- `ds_box_drawing`, `ds_box_wp`: a yellow, blue-bordered text box over a grey rectangle prints
  its fill and border in both kinds.

## Decision

1. `build/print_grid.rs`: shapes, pictures and painting frames print on whole points
   (`printed_rect`, `printed_point`) in every kind but databases (their layouts print through
   `db_items`, unmeasured) and clip-art libraries. Frame text keeps its stored bounds: moving
   text frames to whole points shifted public `Newsletter 3`'s columns (layout 0.060 → 0.085)
   and text layout belongs to `layout`.
2. `build/print_pen.rs`: the pen sits as QuickDraw puts it (`pen_shift`: +½ for odd pens, 0
   for even, −½ for hairlines); a line becomes the filled hull its square pen sweeps
   (`pen_sweep`); rounded-rectangle borders use the radius less half the pen. Arrow heads
   follow their line.
3. `layout/placement.rs`: a group offsets its members by its corner on whole points; the
   master-page placeholder is skipped in the grid pass (the master is placed once per page).
4. Pattern tiles start at `ShapeItem::pattern_origin` (the shape's corner less half its pen)
   in PDF and SVG/HTML, and a patterned area first gets its background colour.
5. Word-processing text boxes (`FramePosition::Frame`) print their fill and border; body,
   header and footer frames stay unpainted (their opaque white fills hid public letterheads).
6. Lines in PDF and SVG that are still strokes (databases) get square caps.

## Consequences

Public documents changed by the render (218 of 341; `compare.sh`, same goldens): 8 better by
the comparison's threshold (layout −0.02 or words +0.01), 1 worse, `Income Statement`
(+0.021: its frames now sit exactly where AppleWorks's PostScript draws them, `10.5 77.5 901
14 rS`; the 32 × 32 layout map of its scaled landscape page moves a cell boundary). Per kind
over the changed documents: drawings 0.0595 → 0.0541, databases 0.0437 → 0.0424, spreadsheets
0.0773 → 0.0786, word processing 0.1141 → 0.1126; words and page counts unchanged. Private
word-processing set (800 printed): 599 render differently; scored, layout 0.0569 → 0.0544,
words 0.9822 unchanged, same pages 598 → 598, 2 better, none worse.

Left: wallpapers (still the mean colour; no public or private file uses one), PICT opcodes
(no public picture showed a visible gap at the comparison's resolution), irregular wrap of
groups and freehand shapes (ADR 0067/0069: unmeasured), the pen of ovals and arcs (QuickDraw
insets them; the `ds_frac` oval matched to a quarter point), database layouts on whole points.
