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
| 22 | 4 | top and left margin again (`PageSetup::margins_again`; a database prints from them when larger, `database.md`) |

- Source: libmwaw `ClarisWksDocument::readDocHeader`.
- libmwaw puts the 12 extra bytes before the DocHeader in v6 only. Corpus: the word 1 sits at
  offset 20 in all 273 v5 files and 55 v6 files, and at offset 8 in all 21 v1–4 files.
- Validated: word 1, the margins fit inside the page, and no margin below minus the paper's
  size. A margin may be negative: LibreOffice's AppleWorks 6 presentation and
  libmwaw-regression `presNimp` put their 640 × 480 slide on portrait US Letter with margins
  156, 30, 156, −58 (the slide runs 58 points past the right edge); before, they had no page
  setup (`page: unknown`) and printed on the Letter fallback. Corpus: 365 of 365 files have
  a valid DocHeader; no other public or private file has a negative margin (every one of
  them validated before).
- The parser keeps the stored margins. libmwaw cuts 50 pt from the right and bottom margins
  when it writes the page (`getFinalPageSpan`).

### Date format

Preferences > Text > Date Format, which every date field of the document prints in: one byte
in the header area, offset 296 in generation 5 files and 348 in AppleWorks 6 (0 `12/29/26`,
1 `Dec 29, 2026`, 2 `December 29, 2026`, 3 `Tue, Dec 29, 2026`, 4 `Tuesday, December 29, 2026`:
the order of the cell date formats). Found by corpus experiment: the byte separates the printed
date of all 36 public generation 5 prints with a date field (31 numeric, 2 long month, 1 short
month, 2 long weekday) and of 80 of 82 private AppleWorks 6 prints (the other two also hold a
typed date). Other generations and values: `None` (printed `m/d/yy`). Model:
`PageSetup::date_format` (`style/date_preference.rs`, ADR 0062).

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

### Which size AppleWorks prints on

AppleWorks 6 prints on the print record's paper (`rPaper` scaled to points by the record's
resolutions), not on the `DocHeader` size, when the two differ; the `DocHeader` still gives
the margins and the text area, measured from the paper's top-left corner. Evidence (emulator
prints, ADR 0039): 64 of 800 private AppleWorks 6 documents store a `DocHeader` size other
than their record's paper, and 63 of them printed on the record's paper (59 A4 → Letter,
3 landscape, 1 reduced record at 80 dpi printed on A4); the page clip AppleWorks writes equals
the record's page rectangle in 797 of 800, and its text area starts at the `DocHeader` margins
minus the paper offset in 795. Public: the three teacurran `*_5.0v1_win-6.2.9_osx.cwk` files
store a portrait `DocHeader` and a landscape record and print landscape
(`paper_corpus_test.rs`). libmwaw uses the `DocHeader` size (portrait for those three; a
public Letter file with the `DocHeader` patched to A4 gives an A4 page span).
`PageSetup::paper_size()` returns it (`style/printed_paper.rs`).

Further `TPrint` fields seen in the corpus (Inside Macintosh, `TPrStl`, right after `rPaper`):
`wDev` (0x0367 in LaserWriter 8 records, other values from other drivers, whose records
LaserWriter 8 replaces by its defaults when printing), then the paper height and width in
1/120 inch. For LaserWriter 8 records these give the physical sheet also when the record is
reduced or enlarged (13 public teacurran `alice_N%` files: `rPaper` 680 × 880 to 6120 × 7920,
`prStl` Letter, printed on Letter). `PrintRecord.sheet` keeps them for `wDev` 0x0367.

### Records from other drivers

Which records the emulator's LaserWriter 8 keeps (ADR 0068; the 341 public prints, stored
paper and imageable area against the PostScript's `%%DocumentMedia` and
`%ADO_ImageableArea`): records LaserWriter 8 wrote (`iPrVersion` 3 at the record's start,
`wDev` 0x03xx: 0x0345, 0x0347, 0x0365, 0x0367, 0x0302) print with their own paper and
imageable area (207; 13 more are Reduce/Enlarge records, above). Every record from another
driver (`iPrVersion` 0, 1, 4, 8, 10, 12, 15, 768, 778, 1024, 1282, 1539, or `wDev` 0x0102,
0x1f03, 0x2c02, 0x6402, …) prints on LaserWriter 8's defaults instead: US Letter, imageable
area 30, 31 – 582, 761 (109 whose values differ, among them `差込データ`'s 594 × 840 page at
72 × 80 dpi, `URGENCE.CWS`'s A4 and `Memo 4`'s 594 × 840; 12 more store those values
already). The defaults are the page setup of the printer chosen at print time (Letter is the
emulator's), not something the file holds, so the renderer keeps the file's record: paper,
margins and the database page clip as stored.

Orientation follows the same rule: the two public landscape records from another driver
(`iPrVersion` 1024, `wDev` 0: `Timesheet`, `Rain Forest Project`) print portrait on the
defaults, the landscape page drawn unscaled from the top-left and cut at the right; the 60
landscape records LaserWriter 8 wrote (`wDev` 0x0345, 0x0365) print landscape. We keep the
file's record (ADR 0075).

### Reduce or Enlarge

Page Setup's scale is not stored as a percentage: the record's paper (`rPaper` at 72 dpi)
is the page enlarged by 100 / scale (1224 × 1584 for 50 % on Letter) and the `DocHeader`
matches it; the physical sheet is the `prStl` size. AppleWorks lays the page out on the
large paper and prints it scaled onto the sheet: public `alice_50%` prints
`PageSize [612 792]` with its 1152 × 1468 printable area as the page clip, 31 pages like the
unscaled copy. `PrintRecord::print_scale()` (`style/print_scale.rs`) gives the factor
(sheet / paper, both sides alike within 2 %, the sheet turned to the paper's orientation;
`None` within 1 % of 1 and outside the driver's 25–400 %: `alice_10%` printed unscaled);
the PDF writer draws each page scaled by it onto the sheet (`DocumentInfo::print_scale`).
HTML and SVG keep the logical page.

### Page clip

AppleWorks clips every printed page to the record's imageable area (`gS 0 0 W H rC`, the
first clip after `%%EndPageSetup`, is the record's page rectangle in every public print). A
word-processing document whose stored margins reach outside that area prints cut there:
the teacurran `alice_N%` and `alice_landscape` files store zero side margins (and
`alice_landscape` zero top and bottom ones), lay their text out from the paper's edge and
print the first 18 to 20 points of every line, and the lines past the bottom, cut off. The
renderer cuts a word-processing page to the area in that case only (`build/print_clip.rs`,
ADR 0070); with margins inside it nothing can cross, so the page stays uncut. Drawings cut
to their grid cell (ADR 0045) and databases their records' text (ADR 0063).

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

## First page number

Format > Document, "Start at page": the number the first page prints, a big-endian u16 at
offset 96 of generation 5 files and 100 of AppleWorks 6 files (`style/page_numbering.rs`,
ADR 0074). Corpus experiment against AppleWorks's prints: 272 of the 273 public generation 5
files hold 1; the `Business Plan` stationery holds 0 and prints `Page 0`, `Page 1`, … on its
six pages; all 55 public AppleWorks 6 files hold 1. Of the private AppleWorks 6 prints whose
word is not 1, 155 pages print start + page − 1 at the place our page number sits and 61 the
page index (documents whose sections restart their numbering are the likely rest). Values
over 9999 are not taken. Other generations: not known (numbering starts at 1). Page number
fields (headers, footers and the body, `run_field.rs`) count from it; the page count does not
change.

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
