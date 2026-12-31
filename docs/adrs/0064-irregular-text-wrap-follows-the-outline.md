# 0064. Irregular text wrap follows the shape's outline

Status: accepted (2026-12-31)

## Context

ADR 0061 made text wrap around objects as AppleWorks prints it: a line meeting an object's
keep-out box is cut into the free stretches beside it. The box is the object's bounds grown
by its pen, and sideways by its wrap gutter (record byte 39). Irregular wrap (`pWrp`
`IrWr`, record byte 1 bits 0–1 = 2) was still that box (ADR 0023). How AppleWorks wraps
irregularly was not measured: which kinds follow their outline, and how the pen, the gutter
and rotation count.

Usage (`cwk json`, counts only): public corpus, 323 files with objects: 124 objects with
regular wrap in 60 files, 4 records with irregular wrap in 2 files (a ClarisWorks 1 database
layout: a rounded rectangle, a text frame and database fields; a ClarisWorks 5 drawing: a
chart), and 5 records storing both bits (value 3) in 2 files. Private set, 1,363 files with
objects: none with wrap set, regular or irregular. Irregular wrap is rare, so the rule is kept
small.

## Decision

Measured on 30 synthetic word-processing documents that AppleWorks 6 makes and prints itself
in the emulator: `tools/emulator/wrap_shapes_specs.py` writes the specs and
`guest/wrap-shapes-documents.applescript` makes them. Each is a body of Helvetica 12
paragraphs with one object at the body's drawing area. One thing varies per document: kind,
gutter (0, 5, 15), pen (0, 1, 6, 8), side, size, rotation, fill, regular against irregular.
The right stretch's first word gives the keep-out's right edge on every line; the left
stretch's last word bounds its left edge.

1. **Ovals, rounded rectangles, arcs and polygons keep text out of their outline.** The
   outline is grown by half the pen (the stroke's outer edge) and then by the gutter all
   round, above and below too: the oval's keep-out in a line's band is the outline's widest
   span within the gutter of that band, widened by the gutter. An oval of 220 × 190 at pen 1 and
   gutter 5 meets its first line 5 pt above its top. Its right edge falls 415, 436, 451, 461,
   468, 473, 476, 477 on successive lines, and the model gives 414.6 … 477.5, within a
   point on every line. The same holds for gutter 0 and 15, pen 0 and 6, small, tall,
   left- and right-hand ovals, two ovals, and an unfilled oval. Rounded rectangles follow
   their corner radius (474 on the corner line, 477 along the side). An arc wraps as its pie
   wedge: a 90° arc keeps the text left of its centre line and follows the curve on the right,
   and a 180° arc frees the lines above its centre. A polygon follows its edges, and the lines
   below its lowest vertex run the full width, where the box would still cut them.
2. **Lines keep text out of their printed stroke.** That is QuickDraw's square pen centred on
   the line (AppleWorks prints a pen-8 line as that swept hexagon), grown by the gutter. At
   pen 1 this lands within a point. At pen 8 AppleWorks keeps about 2 pt more than the model,
   and still much less than the box.
3. **Rectangles, pictures, frames and rotated objects keep the box.** An irregular rectangle
   prints like a regular one. Pictures wrap by their bounds whatever they show: a bitmap disc,
   a triangle and a QuickDraw oval give the same cuts as a regular picture. Text frames do the
   same. A rotated object wraps by its unrotated shape: a rectangle at 30° gives the unrotated
   rectangle's box, regular or irregular, and an oval at 45° gives the unrotated oval's
   outline.
4. **Both sides, no minimum stretch.** As for regular wrap, every stretch beside the outline
   takes whole words, left then right. Stretches of 23 and 25 pt take a short word. A line
   whose stretches take no word stays empty, and the text goes on on the next line of the
   grid. An oval leaving about 40 pt on each side for eight lines gets no text there, and
   the text resumes on the grid line where the waiting word fits.

Implementation: `build/wrap_outline.rs` turns the shape geometry (`shapes::geometry`, arcs as
wedges, rotation not applied) into keep-out slices 0.5 pt tall (`layout::OUTLINE_SLICE`). Each
slice spans the grown outline over its band, and `free_stretches` needs no change.
`layout::wrap::below` moves a line that no stretch beside slices takes down one line height,
not below the object. `wrap_objects::keep_out` uses the slices for irregular wrap and the
box otherwise.

## Consequences

The 30 synthetic documents (print comparison against AppleWorks's own prints): mean layout
0.123 → 0.045. 21 documents changed, 18 better by the 0.02 bar and none worse. Lines go
0.366 → 0.033, the pen-8 line 0.399 → 0.040, arcs 0.222 / 0.189 → 0.021 / 0.032, the polygon
0.179 → 0.019, ovals 0.05–0.18 → 0.02–0.03. Rectangles, pictures, text frames and regular wrap
are unchanged. No public or private document's text moves: the public irregular objects are
a chart (a box) and a database layout's objects, which a database does not wrap. Public and
private print-comparison numbers are unchanged (`docs/learnings/print-comparison.md`).

Open: the extra 2 pt AppleWorks keeps round a pen-8 line. Irregular wrap of freehand
(smoothed open polygons) and of grouped objects was not printed; open polygons take the
line rule and groups keep the box. The synthetic drawings (a text frame sent to the back
behind objects with wrap set) printed no wrap at all in AppleWorks 6, while our renderer wraps
a drawing's text box around wrap objects in front of it (ADR 0023). That is a lead for
drawings, not changed here.
