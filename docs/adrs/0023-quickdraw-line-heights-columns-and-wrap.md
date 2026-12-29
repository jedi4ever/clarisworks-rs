# 0023. Line heights from QuickDraw's whole-point font metrics; section columns and text wrap in the PDF layout

Status: accepted (2026-12-29)

## Context

The PDF layout advanced lines by the bundled Liberation faces' own metrics (ascent +
descent + line gap, fractional): Times 12 ran 13.8 points a line where AppleWorks, which
measures with QuickDraw, uses 12. Documents ran onto extra pages (public corpus: 112 of 154
word-processing files had the page count AppleWorks stored in the page setup; private set:
1,010 of 1,360; private 1394 spilled one short line onto page 2), and text boxes needed a
fifth more height than their frames (DEAD-ENDS "Text boxes clipped to their stored
height"). Section columns of a body not laid out through frames were set as one column,
and text did not wrap around page objects.

QuickDraw's `GetFontInfo` (Inside Macintosh: Text, Font Manager) gives ascent, descent and
leading in whole points; a line's height is their sum, the tallest run of the line deciding.
No line-break cache is stored in the file to calibrate against (libmwaw's `TextZoneSz`
entries hold character counts and memory handles), but the page setup stores AppleWorks'
own page count (`pages: A across x D down`), which a page-count comparison can use. On
the private set the stored count was matched best (1,173 of 1,360) and the visual score was
highest (1,199) with whole-point rounding of each metric; truncating, dropping the line gap
or rounding the sum scored lower (`docs/DEAD-ENDS.md`).

## Decision

- **Classic Mac families** (Chicago, New York, Geneva, Monaco, Palatino, Times, Helvetica,
  Courier, Symbol, matched by exact family name) use the `GetFontInfo` values measured on
  Mac OS 9.0 (bitmaps preferred) and published as facts by the `systemless` project (its
  `quickdraw/fonts/classic_metrics.rs`: one rule per family and field plus 9 and 10 point
  exceptions). Only the numbers are used; the code (`fonts/mac_metrics.rs`) is our own and
  nothing from Apple's fonts is bundled.
- **Every other font** (TrueType: Arial, Times New Roman, … drawn with the metric-compatible
  Liberation faces) uses the face's ascent, descent and line gap, each rounded to whole
  points, as QuickDraw reports them for outline fonts.
- Text is still drawn with Liberation; only the line advance changes. `TextStyle.mac_font`
  carries the classic family; `FontSet::metrics` chooses.
- **Sections** (`TextSection` column widths at +14, gaps at +32, start-on-new-page at +52 bit
  0–1; libmwaw `readTextSection`) set the columns of the single-flow body: the `PageCursor`
  fills columns left to right, a column break moves to the next column, a section starts
  below the page's content or on a new page. Columns are not balanced. AppleWorks 6 bodies
  shown in frames keep flowing through their frames (`linked_frames`).
- **Text wrap**: page objects whose `GraphicStyle.wrap` is Regular or Irregular push lines
  aside: a line takes the widest free stretch of its column beside the objects' bounding
  boxes plus a 3-point gutter (an irregular wrap is approximated by the box), or moves below
  them when less than 36 points are left. The body wraps around every such object on its
  page except its own frames and headers/footers; a text box around the wrap objects in
  front of it.

## Consequences

Measured on the private set (1,364 previews scored) and the public corpus, step by step in
`docs/learnings/visual-checks.md`: visual score 1,128 → 1,199 of 1,364 (`text-flow` 63 → 17),
stored page count matched 1,010 → 1,173 of 1,360 private files and 112 → 146 of 154 public
ones; 1394 fits on one page. Lone text boxes keep their 1.2 × height + 4 room: exact frames
scored the same and lost a public line (DEAD-ENDS). Bold,
italic and other Mac families (Charcoal, Lucida Grande, …) use the rounded Liberation
metrics; their real values may differ by a point. Line breaking still uses Liberation
widths, not the Mac fonts'.
