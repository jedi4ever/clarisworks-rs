# 0049. One drawing for every page writer: PDF as the reference, HTML and SVG measured against it

Status: accepted (2026-12-30)

## Context

The PDF, HTML and SVG writers should show the same pages: the viewer's document tab is the
HTML writer, downloads are PDF, `cwk svg` is the vector export. A QuickTime `'PDF '` picture
that was right in the PDF and a grey stand-in in the viewer showed that nothing checked the
writers against each other. A new check (`tools/parity/`, `make writer-parity`) rasterises
our own PDF (poppler) and our HTML and SVG (headless Chromium with the bundled Liberation
fonts) at the same resolution and compares them page by page. On the 349 public documents it
found, besides the pictures fixed on their own branch:

- HTML text drawn with the browser's own advances, while the PDF spreads each segment to the
  width layout gave it (whole-point QuickDraw advances, ADR 0040): lines ended up to several
  points early or late (299 of 349 documents have segments off by more than 3 points);
  browsers also kerned and made ligatures the PDF does not.
- Reduce or Enlarge (ADR 0039) applied only by the PDF writer: the 9 scaled documents had
  HTML pages of the wrong size.
- Hairlines (1/64 point) and half-point lines drawn to scale by the browser, faint or
  invisible, where PDF viewers draw at least one device pixel (63 documents with hairlines).
- `cwk svg` was not a writer of the layout model at all but a quick view of `Document::layout`
  (zones as placeholders, text wrapped by an estimated glyph width): mean page difference
  0.58 against the PDF, against 0.13 for HTML.

## Decision

1. **The PDF writer is the reference drawing.** Every page writer draws the same
   `RenderPage`s, and a difference from the PDF is a bug of the other writer unless listed
   as accepted in `docs/learnings/writer-parity.md` (CJK `.notdef` boxes, browser pixel
   snapping, fonts the viewer substitutes).
2. **Text spread is shared** (`text_spread::spread_per_glyph`): the points added after every
   glyph so a segment fills its laid-out width. The PDF adds it to each glyph's advance (as
   before), HTML writes it as `letter-spacing` (with `font-kerning: none` and no ligatures),
   SVG as the `letter-spacing` attribute. With the bundled or a metric-compatible font, text
   then ends where the PDF's ends.
3. **Reduce or Enlarge is a document property** (`DocumentInfo::from_document` /
   `metadata::print_scale`): the HTML page box and the SVG `width`/`height` are the sheet,
   their content scaled onto it, as in the PDF.
4. **Lines thinner than one CSS pixel (0.75 point) are drawn one pixel wide at any zoom**
   (`stroke-width="1" vector-effect="non-scaling-stroke"`) in HTML and SVG, as PDF viewers
   draw them; thicker lines keep their width.
5. **SVG is the third writer of the layout model** (`render_svg`, `render_svg_with`,
   `write_svg`): shapes and grids are the HTML writer's SVG elements, text is one `<text>` per
   segment at its baseline with the PDF's underline and strike-through bars as rectangles,
   pictures are full-resolution `data:` URIs, table cells and cut pages are clipped. The
   object view it replaces is gone; `Document::layout` stays for callers who want the placed
   objects.
6. The parity check is a measurement, not a gate: it needs Docker and Chromium, so it is
   `make writer-parity`, not part of `make check`; unit and golden tests pin each fix.

## Consequences

- Public set, HTML against PDF: mean fine page difference 0.130 → 0.087, wrong page sizes
  180 → 0, pages drawing under 90 % of the PDF's ink 24 → 6; SVG 0.585 → 0.065.
- HTML text widths depend on the viewer having Liberation or the metric-compatible Times New
  Roman / Arial / Courier New; other fonts keep line starts and ends but not glyph positions.
- A printed HTML hairline is one CSS pixel (0.75 point), thicker than a printer's hairline.
- `cwk svg`, `renderSvg` and `to_svg` now give the laid-out pages (page count of the PDF,
  headers, footers, tables, spreadsheets and databases), not one page per drawing-grid cell
  of `Document::layout`.
