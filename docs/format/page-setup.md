# Page setup: DocHeader, print record, DocInfo

The structures between the file header and the first zone that describe the page. Parser
module: `style/page_setup.rs`, `style/print_info.rs`. Model: `Document.page`
(`PageSetup`). All values are big-endian; distances in points (1/72 inch).

## Layout of the header area

| Order | Structure | Where |
|---|---|---|
| 1 | file header (generation, `BOBO`, …) | offset 0 ([header.md](header.md)) |
| 2 | DocHeader | offset 8; offset 20 in v5–6 |
| 3 | rulers, v1–3 only ([styles.md](styles.md)) | ends at the print record |
| 4 | print record | found by scanning, see below |
| 5 | blocks with a 32-bit length each | 0 (v1), 7 or 8 (v2), 4 (v4), 3 (v5–6) |
| 6 | DocInfo | ends where the first `DSET` zone starts |

## DocHeader

| Offset | Size | Field |
|---|---|---|
| 0 | 2 | always 1 |
| 2 | 4 | a memory pointer, no meaning on disk |
| 6 | 4 | 0 |
| 10 | 2 | page height |
| 12 | 2 | page width |
| 14 | 8 | margins top, left, bottom, right (i16) |
| 22 | 4 | top and left margin again |

- Source: libmwaw `ClarisWksDocument::readDocHeader`.
- libmwaw puts the 12 extra bytes before the DocHeader in v6 only. Corpus: the word 1 sits at
  offset 20 in all 273 v5 files and 55 v6 files, and at offset 8 in all 21 v1–4 files.
- Validated: word 1, no negative margin, and the margins fit inside the page. Corpus: 349 of
  349 files have a valid DocHeader.
- The parser keeps the stored margins. libmwaw cuts 50 pt from the right and bottom margins
  when it writes the page (`getFinalPageSpan`).

## Print record

A zero word, a size word (at least 0x78), then the Mac `TPrint` record (Inside Macintosh:
Imaging, Printing Manager): version, device, vertical and horizontal resolution (dpi), the
printable page rectangle (top, left, bottom, right; origin at its own top left), then the
paper rectangle in the same coordinates, so the paper's top/left are usually negative.
Source: libmwaw `ClarisWksDocument::readPrintInfo`.

Its offset depends on the v1–3 rulers and on DocHeader parts not decoded here, so the parser
scans from the end of the DocHeader. A candidate is accepted when the page rectangle starts at
0,0, the paper encloses the page, and length-prefixed blocks after it end exactly at the
DocInfo. Corpus: exactly one candidate in each of the 349 files, at the offset libmwaw uses in
the 348 files where libmwaw finds a print record.

Model: `PageSetup.print` (`PrintRecord`: dpi and both rectangles, in printer dots).

## DocInfo

| Generation | Size |
|---|---|
| v1 | 352 |
| v2–5 | 372 |
| v6 | 374 |

The DocInfo ends where the first `DSET` zone starts (corpus: 349 of 349).

| Offset | Size | Field |
|---|---|---|
| 16 | 2 | header text zone id (0: none) |
| 20 | 2 | footer text zone id (0: none) |
| 30 | 2 | pages across |
| 32 | 2 | pages down |

- Source: libmwaw `ClarisWksDocument::readDocInfo`.
- Corpus: in all 349 files a non-zero header or footer id names a text frame that libmwaw also
  types as header or footer.
- Validated: zone ids not negative and both page counts at least 1. Otherwise the four fields
  are `None`.

## How libmwaw's page differs from the stored one

`reports/pages.md` compares our page setup with libmwaw's first page span (oracle from
`make page-oracle`, baseline `reports/pages-baseline.txt`). To compare like with like, the
differential applies libmwaw's own steps to our model:

- v1–4 and v6: size and margins from the DocHeader, then 50 pt cut from right and bottom
  margins (minimum 0).
- v5: libmwaw does not read the DocHeader at offset 20, so it uses the print record. Paper
  size scaled to 72 dpi; top/left margin = −paper top/left, capped at 14 pt, with the excess
  added to bottom/right; right/bottom = paper size − page size; then the 50 pt cut.

Result: 341 of 345 files match. Three v5 drawings, where libmwaw stretches the page to the
drawing (for example 30888 pt tall), and one file where libmwaw finds no print record and falls
back to 0.1 inch margins.

## Checked by hand (teacurran test files)

| File | Size (pt) | Paper |
|---|---|---|
| `blank_a5` | 420 × 595 | A5 |
| `blank_b5` | 499 × 709 | ISO B5 |
| `blank_legal` | 612 × 1008 | US Legal |
| `blank_land` | 792 × 612 | Letter, landscape |
| `blank_tabloidex` | 864 × 1296 | 12 × 18 inch |
| `blank_margin` | 612 × 792, margins 71 | Letter |
| `brownfox_indent` | 612 × 792, margins 72 | Letter |

## Pagination height (layout)

`Document::layout()` paginates with `PageSetup::text_height()` (paper minus top and bottom
margins) and falls back to `PageSetup::letter()` when the `DocHeader` does not validate. Two
graphics facts refine the pagination height without changing `Document.page`: a zone's own
page record and a drawing's master-page record, each used only when between half and the
whole height (`graphics.md`, "Coordinates and pages").
