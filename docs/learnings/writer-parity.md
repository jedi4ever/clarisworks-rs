# Writer parity: our HTML and SVG pages against our PDF pages

The PDF, HTML and SVG writers draw the same `RenderPage`s (ADR 0018, 0049), so in principle
they show the same pages. In practice each writer had its own gaps: a QuickTime `'PDF '`
picture was right in the PDF and a grey box in the viewer (whose document tab is the HTML
writer). This file lists every place where HTML or SVG drew less than (or differently from)
the PDF, how it was measured, what was fixed and what is left. The PDF is the reference
(ADR 0049).

## The check

`make writer-parity` (Docker; not part of `make check`) runs `tools/parity/run.sh`:

1. `render.py` (host): `cwk pdf`, `cwk html`, `cwk svg` for every file, plus
   `writer_census` (`crates/clarisworks-render/examples/`): per document, counts of the layout
   features a writer may draw differently (hairlines, patterns, gradients, rotation, text
   effects, PDF pictures, Reduce or Enlarge, segments whose glyphs are spread more than 3
   points, …).
2. `rasterize.py` (image `cwk-parity`: `mcr.microsoft.com/playwright/python:v1.49.1-noble`
   with poppler, `--network none`, capped CPUs): the PDF with `pdftoppm`, every
   `section.page` of the HTML and every SVG file with headless Chromium, all at 100 dpi
   (Chromium device scale factor 100/96), at most 20 pages per document. The image's
   Liberation fonts are replaced by the files the PDF embeds, so font files are not a
   difference.
3. `compare.py` + `metrics.py`: per page, `layout` (the 32x32 metric of `tools/visual` and the
   print comparison), `fine` (the same formula on 128x128 maps, which sees a missing line or
   a shifted word), `ink` (the other page's darkness over the PDF's; below 0.9 it draws
   less), colour shares and whether the page sizes match.
4. `report.py`: per writer, means, page-count and page-size mismatches, the **noise floor**
   (the `fine` of non-blank pages of text-only documents, where only the rasterisers differ),
   pages over a floor, and for the documents over it how often each census feature occurs
   among them versus among all documents (the likely causes), worst documents (public by
   name, private by `fNNNN` id only); `--before OLD/parity.jsonl` lists documents that got
   better or worse.

Private set (tatoine only): `PARITY_WORKERS=5 tools/parity/run.sh cwk
~/cwk-test/flat/files/private WORK --manifest
/tank/cwk/cwk-emu/goldens/private-partial/manifest.jsonl --census writer_census` in a
chmod-700 work dir; nothing but the report leaves the box.

## Audit: where HTML and SVG drew less than the PDF

| Gap | Writer | Status |
|---|---|---|
| Text spread: the PDF spreads each segment's glyphs to its laid-out width (whole-point QuickDraw advances, ADR 0040); HTML drew the browser's own advances, so lines ended early or late (299 of 349 public documents have segments off by more than 3 points) | HTML | **fixed**: `letter-spacing` from the shared `text_spread` (ADR 0049) |
| Kerning and ligatures applied by the browser, not by the PDF | HTML | **fixed**: `font-kerning: none`, `font-variant-ligatures: none` |
| Reduce or Enlarge (ADR 0039): the PDF page is the sheet with the page scaled onto it; HTML kept the unscaled page (9 public documents) | HTML | **fixed**: the section is the sheet, `.sc` scales the page |
| Hairlines (1/64 point) and lines under 0.75 point drawn to scale by the browser, faint or invisible; PDF viewers draw at least one device pixel (63 public documents with hairlines; form boxes and chart frames vanished) | HTML, SVG | **fixed** for plain lines and the table grid: one CSS pixel at any zoom (`vector-effect: non-scaling-stroke`); patterned lines keep their width (one pixel sampled their tile far darker than the PDF) |
| `cwk svg` was a quick object view of `Document::layout`: spreadsheet, painting and database frames as labelled placeholders, text wrapped by an estimated glyph width in one size per frame, no headers, footers, tables, page fields, footnotes, patterns or gradients, a different page count | SVG | **fixed**: SVG is the third writer of the layout model (ADR 0049) |
| QuickTime `'PDF '` pictures: the PDF embeds the page as vectors, HTML and SVG show the grey stand-in pixels | HTML, SVG | **fixed** on main (ADR 0047: drawn as pixels with hayro, full resolution in `cwk html` and SVG); the census counts them (`pdf_pictures`: 0 public, 2 private documents) |
| `RenderPage.clip` (drawing pages cut to their cell), rotated and mirrored pictures, rotated text frames | HTML, SVG | done on main (feat/embeds, ADR 0045); SVG draws them through the model now |
| Underline and strike-through: the PDF draws bars at 0.12 em below / 0.3 em above the baseline, 0.05 em thick; HTML uses the font's own `text-decoration` metrics, double underlines a browser-chosen gap | HTML | **fixed** for thickness and underline position (`text-decoration-thickness`, `text-underline-offset` from the PDF's constants); the strike-through height and the double underline's gap stay the browser's; SVG draws the PDF's bars |
| Outline and shadow letters: `-webkit-text-stroke` and `text-shadow` with the PDF's pen and offset | HTML | same drawing; not measurable on the public set (no document uses them) |
| Characters outside the bundled fonts (CJK): the PDF draws `.notdef` boxes, HTML and SVG real text with fallback fonts | PDF | accepted, the PDF is the weaker writer here (ADR 0016, 0018); the two worst public documents |
| Text baselines: Chromium snaps HTML glyph baselines to whole device pixels (±0.5 px), poppler draws them where they are | HTML | rasteriser noise (probe: a baseline moved in 0.1 pt steps jumps by whole pixels); part of the noise floor |
| Large SVG text: Chromium lays SVG text out with the font size quantised to device pixels, so 65 pt text ends about 1 % short of the PDF's | SVG | rasteriser noise |
| Line widths: poppler rounds a 1.4 px line up to 2 px (stroke adjustment), Chromium antialiases it | HTML, SVG | rasteriser noise |
| Fonts not embedded in HTML (4.2 MB) | HTML | accepted: with Liberation or the metric-compatible Times New Roman / Arial / Courier New the spread makes text end where the PDF's does; other fonts keep line starts and ends |
| Pattern tiles aligned to the page's top-left (SVG `userSpaceOnUse`) | HTML, SVG | same as the PDF for page heights that are multiples of 8 points; unmeasured otherwise |
| Enlarged bitmaps: browsers smooth enlarged pictures | HTML, SVG | under the noise floor on the 5 public documents with them |
| Links, bookmarks, outline, metadata | SVG | not written (the PDF has annotations and an outline, HTML links and ids); open |
| Tab leaders, page fields, footnotes, table borders and headings, database widgets, arrow heads, gradients, patterns, rotation, super- and subscript | all | laid out once in the model, drawn by every writer; no difference found beyond the rows above |
| Markdown | Markdown | a reading-order writer (ADR 0026): no positions, shapes or page layout by design; pictures (`'PDF '` ones as `.pdf` files) and EPS as links |
| `HtmlImages::FitToFrame` shrinks pictures for the viewer's screen tab | HTML | intended (ADR 0018 addendum); `cwk html` keeps every pixel |

## Numbers

Before = main at the branch point, after = this branch with main merged (30 Dec 2026), 100
dpi, at most 20 pages per document. Public: 349 corpus files; private: 1,367 AW6 documents
on tatoine (counts only). `layout`/`fine` are means over pages (0 = same pixels).

| Writer | Set | Pages | Page count / size differs | layout | fine | text-only noise p99 | ink < 0.9 pages | colour drop pages |
|---|---|---|---|---|---|---|---|---|
| HTML | public | 1,244 | 0 docs / 180 → 0 pages | 0.0440 → 0.0316 | 0.1298 → 0.0873 | 0.261 → 0.205 | 24 → 6 | 2 → 2 |
| HTML | private | 3,992 | 0 / 0 | 0.0429 → 0.0365 | 0.1466 → 0.1256 | 0.305 → 0.258 | 4 → 0 | 4 → 3 |
| SVG | public | 970 → 1,244 | 53 docs → 0 / 180 → 0 pages | 0.4106 → 0.0265 | 0.5845 → 0.0646 | 0.992 → 0.100 | 260 → 3 | 91 → 2 |
| SVG | private | 3,987 → 3,992 | 8 docs → 0 / 0 | 0.4916 → 0.0256 | 0.6927 → 0.0682 | 1.000 → 0.123 | 1,816 → 2 | 1,017 → 5 |

The census features that looked like causes before the noise floor existed (underlines in
77 of 96 public documents over a 0.05 floor, hairlines 53/63, thin lines 35/36, pattern fills
25/46, pattern lines 12/16, Reduce or Enlarge 9/9, raised text 7/8) are, measured against the
noise floor of text-only pages, down to: HTML underline 5/96, pattern fills 2/46, Reduce or
Enlarge 1/9, hairlines, thin lines, pattern lines, raised and rotated text 0; SVG (whose floor
is half HTML's, so it sees more) underline 20/96, pattern fills 16/46, clipped cells 13/62,
hairlines 7/63, thin lines 5/36, pattern lines 4/16. The two worst documents in both writers
are the CJK ones where the PDF draws `.notdef` boxes. The PDF's underline metrics in HTML moved
31 public pages a little closer and 10 a little further (mean `fine` 0.0889 → 0.0886 on the
underlined documents): kept, as it removes a known difference rather than tuning a score.

Fixes tried and dropped: a one-pixel minimum for every thin line (it made patterned thin lines
far darker than the PDF's; patterned lines now keep their width).

## Word and Excel (ADR 0078)

The DOCX and XLSX writers are not drawn by us: OnlyOffice renders them (`make
office-compare`, headless, no network) and the print scorer compares those pages with our
PDF. Public corpus, per page (ADR 0078 has the per-document numbers and AppleWorks's side):

| DOCX kind | documents | same page count | layout | words in place | words in any order |
|---|---|---|---|---|---|
| word processing (135 flowing, 22 fixed pages) | 157 | 143 | 0.241 | 0.706 | 0.794 |
| drawing | 99 | 99 | 0.034 | 0.966 | 0.975 |
| spreadsheet | 55 | 55 | 0.061 | 0.792 | 0.971 |
| database (a table, not the printed layout) | 48 | 30 | 0.748 | 0.190 | 0.255 |

What moved the numbers: naming the metric-compatible Windows faces, spreading every run to
our layout's whole-point widths (`w:spacing`) and giving "single" lines our Mac line height
(drawings 0.052 → 0.029 layout, 0.933 → 0.971 words per document; Newsletter 2 and the
Olympic Project from 4 and 8 OnlyOffice pages back to our 2 and 4 once newsletters keep
fixed pages); one paragraph per laid-out line in text boxes, allowed to overrun instead of
wrap. Flowing word processing scores below fixed text boxes (0.896 against 0.987 words per
document) and is kept for editability. XLSX is checked structurally (cell values against
`cwk table`), not by print.

## Lessons

- Measure the measurement first: the first run scored every blank page 1.0 because
  Chromium's element screenshot took one extra pixel row of the grey viewer background; the
  rasteriser now removes the viewer chrome and cuts each shot to the page's own size.
- A metric normalised by ink exaggerates sparse pages (one line of text scores 0.28 from
  antialiasing alone): read the noise floor before chasing a high score.
- A fix that helps most documents can hurt a few: the one-pixel minimum line made patterned
  thin lines darker than the PDF's (the report's before/after list showed the one document),
  so patterned lines are excluded.
- An OnlyOffice render is another writer's layout, not ours: compare words in any order as
  well as in place (a floating table's text comes before the text boxes over it), and weigh
  documents once as well as pages (one 60-page book that drifts a page outweighs fifty
  letters).
