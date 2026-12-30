# 0045. Spreadsheet frames, charts, page edges and turned pictures print as AppleWorks prints them

Status: accepted (2026-12-30)

## Context

After the drawing and spreadsheet print work (ADRs 0041, 0042) the public corpus still
differed from AppleWorks 6's own prints (emulator, ADR 0031) where a document shows a
spreadsheet in a frame, holds a chart or turns a picture:

| | Public documents | What we printed | What AppleWorks printed |
|---|---|---|---|
| spreadsheet frames in drawings | 6 (11 frames) | the frame's rectangle only | the cells the frame shows |
| spreadsheet frames in word processing | 8 (9 frames) | nothing (other kinds do not paint frames, ADR 0041) | the frame's fill, the cells, its border |
| charts | 11 (13 charts) | nothing | the chart: frame, title, plot, legend |
| turned or mirrored pictures | 2 | upright | turned counter-clockwise; `Garage Sale Sign`'s left arrow mirrored |
| objects past a drawing page's cell | 15 drawings | whole, on the page of their centre | cut at the text area on every page, the rest on the neighbouring page |

The frame records store no scroll position; `Olympic Project` shows one table in two frames,
the second continuing where the first stops. The chart blocks were not decoded at all
(libmwaw skips them); `docs/format/charts.md` records what the corpus confirms.

## Decision

1. A frame showing a spreadsheet zone (other than a spreadsheet document's own zone 1)
   prints that sheet's cells from A1 with the sheet's stored geometry, styles, formats,
   borders and grid flag (the spreadsheet print code of ADR 0042), cut at the frame's edges.
   A later frame of the same sheet continues below the rows the earlier frames hold whole.
2. Its fill is painted before the cells in every kind of document and its border after them.
   This narrows ADR 0041's "frames are painted in drawings only" for spreadsheet frames: the
   white fills that made database layouts vanish belong to text and database frames.
3. A chart prints its own rectangle (stored fill and border) and its title in the stored title
   box. The plot is not drawn until the series layout, axis scale and colours are decoded
   (a plot from guessed rules would break the "never guess" rule of `AGENTS.md`).
4. A drawing's pages are cut to their cell of the canvas (`RenderPage::clip`, the text
   area); an object reaching into a neighbouring cell is copied there, moved by the cell's
   offset (text blocks excepted). This replaces ADR 0041's "nothing is clipped".
5. Pictures turn by their rotation word like shapes and text boxes, and a picture whose
   record byte 1 holds 0x08 is mirrored left to right (`GraphicObject::is_mirrored`), in the
   PDF, HTML and SVG writers; the SVG writer also turns text frames.

## Consequences

- Public drawings: same page count 95 of 95, mean layout 0.083 → 0.063, words 0.963 → 0.980;
  word processing 0.139 → 0.136, words 0.973 → 0.976; spreadsheets layout 0.211 → 0.210
  (chart frames; cells unchanged); databases unchanged; private set (word processing)
  unchanged: 799 of 800 same page count, layout 0.076, words 0.980
  (`docs/learnings/print-comparison.md`, "Embedded frames, charts, page edges and turned
  pictures").
- `ObjectKind::Chart` carries the decoded chart (`Chart`); `ImageItem` has `rotation` and
  `mirrored`.
- `RenderPage` has a `clip`; the PDF writer clips the page's content, the HTML writer wraps
  it in a full-page box with a `clip-path`.
- Open: the chart plot; `Business Plan` numbers its pages from 0 and no stored field for that
  was found.
