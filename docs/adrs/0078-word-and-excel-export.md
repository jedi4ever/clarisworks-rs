# 0078. Word and Excel export: our own DOCX writer, rust_xlsxwriter, OnlyOffice as the oracle

Status: accepted (2027-01-01). Builds on [ADR 0038](0038-natural-library-flow.md) (the
renderer's `internals` layer), [ADR 0049](0049-one-drawing-for-every-page-writer.md) (text
spread shared by the writers), [ADR 0059](0059-presentations.md) and
[ADR 0073](0073-clip-art-libraries.md) (slides and contact sheets as pages), and the print
comparison (`docs/learnings/print-comparison.md`). Guide: [office-export.md](../office-export.md).

## Context

Other tools offer DOCX and XLSX (`docs/learnings/other-parsers.md`, gap 6); archives and
users want an editable copy, not only a PDF. The maintainer decided (2026-12-31): XLSX with
`rust_xlsxwriter`; DOCX with `docx-rs` only if a spike shows it writes five hard cases
without patching, else our own writer; visual checks only with OnlyOffice, headless, in a
container without network, as a black-box oracle (AGPL-3.0: never vendored or linked); no
Microsoft cloud, LibreOffice or Google.

## Spike: `docx-rs` on five hard cases

`spikes/005-docx-rs` writes each case with our PDF writer (the reference), our DOCX writer
and `docx-rs` 0.4.22, renders both DOCX files with OnlyOffice and scores them with the print
scorer and a word-offset check (`tools/office/word_offsets.py`):

| Case | `docx-rs` | ours | layout diff (docx-rs / ours) |
|---|---|---|---|
| 1 hanging indent with a tab stop | written | written | 0.060 / 0.060 |
| 2 exact line spacing, space before/after | written | written | 0.128 / 0.128 |
| 3 text box at a page position over a shape | **panics** (`not implemented: TODO: Support textBox writer`); no shape API | written | – / 0.008 |
| 4 picture anchored at a page position | written, **not deterministic** (random ids) | written | 0.010 / 0.010 |
| 5 table in body text | written | written | 0.152 / 0.142 |

Words found 1.000 in every render; page counts equal. Where both write a case their renders
are the same; the remaining differences are OnlyOffice's (case 2: the first line's space
before at the page top, +10 pt; case 5: Word's heavier single grid lines against our
hairlines). `docx-rs` builds for `wasm32-unknown-unknown`. Contact sheet of the renders, whole
pages: `~/images/office-spike-cases.png` (maintainer's machine, not in the repo).

Two faults of the first spike run, found on that contact sheet and fixed in the spike:

- **Case 5's reference had empty cells** (scored 0.242 / 0.239 against it). Not a renderer
  bug: the spike laid each cell's text out in a 14 pt row, a 12 pt line needs more, and
  layout drops a line that does not fit its rectangle (`layout/place.rs`, by design: real
  tables size their rows from their text). The spike now uses 18 pt rows in all three
  writers (exact row height in both DOCX files); the reference shows every cell and the
  scores are the ones above.
- **Case 4's red picture was missing from the contact sheet** in every column: the sheet
  showed only each page's top half and the picture sits at y = 500 pt. It was in all three
  PDFs (pdfimages: one 100 × 50 image); the sheet now shows whole pages.

**Decision**: case 3 needs a fork and case 4 a workaround, so `cwk docx` uses **our own
writer**: WordprocessingML written by hand (`crates/clarisworks-office/src/docx`), packaged
with the `zip` crate `rust_xlsxwriter` already brings (no extra crate), every part
deterministic (fixed ZIP dates, sorted parts, ids counted in order).

## Decisions

1. **New crate `clarisworks-office`** (public: `docx`, `xlsx`, `OfficeExt`, `OfficeOptions`,
   `XlsxReport`, `OfficeError`; the DOCX model is public for the spike). It reads the
   renderer's `internals` (layout, paragraphs, placed items, pictures), so it releases at the
   renderer's exact version. Dependencies: `rust_xlsxwriter` 0.109.0 (MIT OR Apache-2.0, no
   default features) and `zip` 9.10.1 (MIT, `deflate`); eight crates new to the lock file
   (`rust_xlsxwriter`, `zip`, `zopfli`, `typed-path`, `nix`, `constant_time_eq`,
   `cfg_aliases`, `zeroize_derive`; all permissive, `make deny` passes).
2. **Word processing flows.** A word-processing body becomes Word paragraphs in reading
   order with their rulers and styles, sections and columns, header and footer (page
   fields), footnotes, inline pictures; page-placed frames, pictures and shapes are anchored
   at their page positions to a paragraph on their page (`flow_anchors`). Most public letters
   and reports store their body as a chain of page frames (the saved page layout); when that
   chain is an ordinary body (one frame per page, the text area's width, near its top) it
   flows too, and its frames' text blocks are left out of the placed objects
   (`main_chain.rs`). 135 of 157 public word-processing files flow; the others (newsletters,
   forms, web-page stationery whose body runs through several frames per page) keep fixed
   pages, as drawings do.
3. **Widths as in our PDF.** Each run gets the letter spacing that makes it as wide as our
   layout's whole-point Mac advances (the spread of ADR 0049, as `w:spacing`, rounded down
   to 1/20 pt), and "single" or multiple line spacing becomes the exact Mac line height; so
   Word breaks lines and pages where our PDF does. Fonts: the metric-compatible standard
   faces (Times New Roman, Arial, Courier New) for the bundled Liberation families.
4. **Fixed pages** for drawings, presentations (one section per slide), spreadsheets,
   paintings, clip-art libraries (their contact sheet) and word processing laid out in
   frames: one Word section per page of our layout, every item at its page position, back
   to front: text as text boxes (one paragraph per laid-out line, exact height, tabs to
   each segment, spread to its width, allowed to run past the right edge rather than wrap),
   pictures as anchored pictures, rectangles, ovals, rounded rectangles, lines and polygons
   as Word shapes, cell grids as floating tables, and what Word cannot draw (gradients,
   patterns, turned or mirrored items, inline graphics of several parts) as a PNG of itself.
5. **Databases** are one table in the DOCX: field names as a repeating header row, one row
   per record with the values `cwk csv` writes. Their XLSX holds the same data typed. (The
   DOCX is the data, not the printed layout, so its print scores against our PDF, which
   prints the layout, are low by design.)
6. **XLSX**: one worksheet per spreadsheet (the document's own, then frames) and database;
   numbers, text, logicals, errors, dates and times as Excel serials (1904 → 1900 day count)
   with formats; number formats (fixed, currency, percent, scientific, decimals, grouping,
   negatives in parentheses, the five date and four time formats); fonts, bold, italic,
   underline, colour, alignment, wrap, borders, fills, column widths, row heights. Formulas
   are translated from the decoded expression tree when every part means the same in Excel
   (references with `$`, ranges, operators, literals, same-named functions;
   `CONCAT` → `CONCATENATE`, `COUNT2` → `COUNTA`), written with the saved result; the others
   keep the saved value and are counted by reason (`XlsxReport`).
7. **Reproducible**: no conversion time, no creation date in the DOCX and 1980-01-01 in the
   XLSX; `CWK_NOW` / `OfficeOptions::now` sets both and the date fields.
8. **Everywhere**: `cwk docx`, `cwk xlsx`; `ViewerDocument.docx()` / `.xlsx()` in the wasm
   module with buttons on the PDF tab of the web viewer and desktop app (made when clicked;
   XLSX only with tables); `/office?format=docx|xlsx` in `cwk serve`. The wasm module grows
   by 0.43 MB gzip (5.87 → 6.30 MB, wasm-web profile without `wasm-opt`; raw 16.2 → 17.9
   MB), under the 1 MB budget, so it is compiled in, not loaded lazily. `make wasm-smoke`
   calls both under Node.
9. **A side effect on bytes**: `rust_xlsxwriter` needs `zip` with `deflate`, which turns on
   `flate2`'s zlib-rs backend for the whole `cwk` binary; PDF and PNG streams compress to
   other bytes (same pixels: the golden PNG was re-blessed after a pixel comparison). The
   renderer used alone is unchanged.

## Verification (`make office-compare`)

OnlyOffice DocumentBuilder 10.0.5 (checksum-pinned tarball on a digest-pinned
`debian:bookworm-slim`, image 561 MB, `tools/office/Dockerfile`) converts with its `x2t`
program under `--network none` (docbuilder's own conversion stamps "Unregistered Version"
on spreadsheets; x2t does not, and may crash on exit after writing the PDF, so success is a
non-empty PDF). Every public corpus file (365) is exported, rendered and scored by the
print scorer against our own PDF and against AppleWorks's print where a public golden
exists; `structural.py` re-reads every file with python-docx and openpyxl.

Print scorer, means over compared pages (layout: 0 same … 1 disjoint; words: share of the
reference's words found in the same order; "any order": found anywhere on the page, since
OnlyOffice writes a floating table's text before the text boxes over it). Run `run3`,
2027-01-01, tatoine:

| DOCX vs | kind | documents | same page count | pages | layout | words | any order |
|---|---|---|---|---|---|---|---|
| our PDF | word processing | 157 | 143 | 1,047 | 0.241 | 0.706 | 0.794 |
| our PDF | drawing | 99 | 99 | 192 | 0.034 | 0.966 | 0.975 |
| our PDF | spreadsheet | 55 | 55 | 260 | 0.061 | 0.792 | 0.971 |
| our PDF | painting | 5 | 5 | 5 | 0.004 | 1.000 | – |
| our PDF | presentation | 1 | 1 | 2 | 0.029 | 1.000 | 1.000 |
| our PDF | database (a table, not the printed layout) | 48 | 30 | 203 | 0.748 | 0.190 | 0.255 |
| AppleWorks | word processing | 151 | 137 | 1,035 | 0.247 | 0.708 | 0.792 |
| AppleWorks | drawing | 95 | 95 | 185 | 0.066 | 0.877 | 0.888 |
| AppleWorks | spreadsheet | 50 | 50 | 250 | 0.096 | 0.769 | 0.848 |
| AppleWorks | painting | 1 | 1 | 1 | 0.000 | 1.000 | – |
| AppleWorks | database | 44 | 26 | 199 | 0.744 | 0.188 | 0.252 |

Per document (each document weighted once) word processing scores 0.150 layout / 0.896
words against our PDF and 0.166 / 0.908 against AppleWorks: the page means are dominated by
the 60-page `alice` samples, where Word's re-flow drifts by one page over the book. Of the
157 word-processing files 135 flow and 22 keep fixed pages. The step from text boxes to
flowing text cost WP fidelity (all-text-box run: 0.141 layout, 0.987 words per document,
155 of 155 same page count) and bought editable documents; spreading text to our widths
took drawings from 0.052 / 0.933 to 0.029 / 0.971 per document.

XLSX renders are not a print format (OnlyOffice prints a sheet with its own page setup, no
gridlines or headings): against our PDF spreadsheets score 0.699 layout / 0.414 words
(36 of 55 same page count), databases 0.823 / 0.069; against AppleWorks 0.704 / 0.407 and
0.823 / 0.064. They are checked structurally instead:

- **Re-read**: 365 of 365 DOCX open with python-docx, 103 of 103 XLSX with openpyxl (with and
  without cached values): 0 failures.
- **DOCX text vs `cwk text`** (share of its words found in order): mean 0.920; word
  processing 0.976, drawings 0.962, databases 0.929, spreadsheets 0.682 (`cwk text` writes a
  sheet's raw values, the DOCX the formatted ones it prints: `0.2` against `$0.20`).
- **XLSX cells vs `cwk table`** (the main sheet's CSV; a number matches within its shown
  decimals, a date on the same day): 27,750 of 28,715 cells match (96.6 %); mismatches: 332
  numbers the CSV shows as text (`0.2$`, custom forms), 270 dates or times the CSV shows in
  another form, 226 zeros and empty times the workbook holds where the CSV shows nothing
  (formula results of empty cells), 131 different texts, 6 different numbers.
- **Formulas**: 6,209 of 6,345 translated to Excel (97.9 %); kept as values: `DAYNAME` 52,
  `MONTHNAME` 30, `NUMTOTEXT` 26, `DAYOFYEAR` 21, `WEEKOFYEAR` 3, `FRAC` 3, `TEXTTONUM` 1.
- **Sizes**: the `cwk` release binary (x86-64 Linux) grows from 18.18 MB to 19.88 MB (gzip
  8.70 → 9.43 MB); the wasm module as in decision 8.
- **Fuzzing**: the new `office` target (parse under the limits, then both exports) ran 180 s
  next to `parse` (467 and 6,527 runs): no crash; one slow unit (a drawing that rasterises
  unsupported items, 0.6 s in release).

The gallery (`tools/office/gallery.sh` → `reports/office/gallery/index.html`, git-ignored)
shows each document as AppleWorks print | our PDF | OnlyOffice DOCX | OnlyOffice XLSX, worst
first; a screenshot is in the maintainer's `~/images/office-gallery.png`.

## Gate (documentation only, no CI job)

A change to `clarisworks-office` keeps: every public file exporting (the corpus test), 0
re-read failures, formula translations at or above 6,209, and the per-kind numbers (the
addendum's, the latest) no worse by more than 0.01 (layout) or 0.01 (words) on
`make office-compare`; per document, no DOCX score worse by more than 0.02 layout or 0.01
words unless the report explains it.

## Consequences

- Word processing opens in Word as editable, re-flowing text with the rulers and styles of
  the original; layout-heavy documents open as fixed pages of text boxes.
- OnlyOffice lays text out with its own glyph advances, so a flowing document can drift by
  a line over tens of pages (the 60-page `alice` samples).
- Not done: RTF/ODT; charts as Word charts (they are pictures); database layouts as Word
  forms; Excel formulas for the AppleWorks-only functions (`DAYNAME`, `MONTHNAME`,
  `NUMTOTEXT`, `DAYOFYEAR`, `WEEKOFYEAR`, `FRAC`, `TEXTTONUM`).

## Addendum (2027-01-01): text the DOCX lost or hid

The maintainer found two defects in the gallery before 1.3.0: `Letter Referral`'s letter-spaced
"C O M P A N Y / N A M E" letterhead missing (only its rule left), and `Invoice`'s Bill to /
Ship to addresses cramped and cut, with a stray "Exten / ded" at the far left. A scan of every
public document (`tools/office/text_loss.py`: words of our PDF missing from the OnlyOffice
render, words in the render's text but not drawn, words moved more than 12 points on fixed
pages) found four causes, all in `clarisworks-office`; the renderer is unchanged.

1. **Letterheads inside a chained body frame were dropped** (`Letter Referral` and its five
   siblings, `Letterhead 2`, `Parent Letter`, `Homework To Do List`, …). The DOCX leaves out
   the text blocks of a body flowed from the saved page frames (`main_chain::in_frames`: most
   of the block inside the frame and its text part of the body's). The letterhead boxes lie
   inside the body frame (72, 36, 468 × 705) and "COMPANY" / "NAME" occur in the body
   ("[COMPANY]", "[NAME]"), so they went too: the letter spacing was not involved (the export's
   `document.xml` had no run of the letterhead at all). Now a short text (under 24 letters
   without spaces) counts as the body's only in a block that fills its frame's height, as the
   body's own blocks do.
2. **Sheet cells that spill were put in the wrong, narrow cell** (`Invoice` and most
   spreadsheets). A cell's text block starts where layout gave it room: a right-aligned
   "Extended" over "Amount" gets the empty cells to its left, so its block began in column A (a
   narrow margin column) and Word wrapped it there; a left-aligned "Paul Brandfeldt" running
   over empty neighbours stayed in its own narrow cell, wrapped, right-aligned by the gap rule
   and cut by the exact row height. Now each text goes to its own cell (where it starts, or
   ends when drawn at the right of its room), merged with the empty cells it covers
   (`w:gridSpan`, margins included), aligned against that span; text wider than its room (a
   note clipped at the sheet's edge in our PDF) gets a negative indent to run out of the cell
   instead of wrapping onto a hidden second line.
3. **Fills painted under a sheet hid its cells** (`Car For Sale Sign`, `Memo 1`): Word draws
   floating tables in the text layer, under every anchored shape in front of the text. Objects
   our page paints before a page's last table are now behind the text (`behindDoc`).
4. **Headers and footers named only by the body's sections were lost** (`Writing an Essay`,
   `Research Paper Presentation`, `About the AppleScripts`, `Letterhead 2`, …): the DOCX used
   the `DocInfo`'s header and footer zones only, which many files leave empty while our PDF
   prints the sections' (`running_by_page`). Word gets the document's own, else the frame most
   pages print, with `w:titlePg` for a bare first page; a body flowed from the saved layout
   puts them where our PDF does (a frame with a stored box inside the text area: the header at
   its top, the footer ending at its bottom).

`make office-compare` before (main `f4ed252`, identical to `run3`) and after, tatoine, public
corpus, DOCX renders (documents / same page count / layout / words / any order):

| DOCX vs | kind | before | after |
|---|---|---|---|
| our PDF | word processing (157) | 143, 0.241, 0.706, 0.794 | 144, 0.232, 0.709, 0.798 |
| our PDF | drawing (99) | 99, 0.034, 0.966, 0.975 | 99, 0.030, 0.975, 0.975 |
| our PDF | spreadsheet (55) | 55, 0.061, 0.792, 0.971 | 55, 0.044, 0.998, 0.998 |
| AppleWorks | word processing (151) | 137, 0.247, 0.708, 0.792 | 138, 0.239, 0.712, 0.796 |
| AppleWorks | drawing (95) | 95, 0.066, 0.877, 0.888 | 95, 0.063, 0.886, 0.888 |
| AppleWorks | spreadsheet (50) | 50, 0.096, 0.769, 0.848 | 50, 0.083, 0.977, 0.867 |

Paintings, the presentation, databases and every XLSX number are unchanged (our PDFs and
XLSX files are byte for byte the same; 86 of 365 DOCX files change). Per document against
our PDF 80 DOCX renders changed, 67 better (beyond 0.02 layout or 0.01 words), none worse;
against AppleWorks 67 better, two worse in words only: `Memo 1` (words in order 0.896 →
0.875, layout 0.065 → 0.043), whose footer is now printed and OnlyOffice writes footer text
first in its PDF, ahead of the page; `URGENCE.CWS` (0.014 fewer words, layout 0.342 →
0.328), whose phone numbers now run past their narrow cells into the next one as
AppleWorks prints them, so the overlapping words are read in another order. The text scan
(databases left out, 317 documents): documents with missing words 60 → 25 (1,018 → 407
words; most left are turned text drawn as pictures and words our PDF cuts at a cell edge),
with words in the text but not drawn 51 → 30 (1,061 → 277), extra words 2,570 → 700. Text
boxes: 8,650 (40 more: the recovered letterheads), one whose exact lines are taller than
the box, as before. Structural re-read: 0 failures, DOCX text against `cwk text` 0.920 →
0.923. The five spike cases export byte for byte as before.

Left (ranked by the scan): a page's objects anchored to a paragraph that Word flows onto
the previous page (`Lab Report`: page 2's charts drawn over page 1's text, 70 hidden words);
long notes in spreadsheet cells that wrap over several rows in our PDF (`Financial Statement
Analysis`, `Personal Finance Statement`, `Sales and Marketing Budget`, `Break-Even
Analysis`: 20 to 25 words of later lines under the exact row height); the web-page
stationery (about 10 words each); turned text drawn as pictures (`Two-Fold` cards, `Hip
Slide`, by design); a gradient letterhead in the body drawn over the header text
(`Letterhead 3`: Word draws headers under body objects); a first page whose section names
another header or footer than the later pages gets the later pages' (`Research Paper
Presentation`: "Page" over its title page; Word's first-page header is not written yet).

## Addendum (2027-01-01): one download menu in both viewers

Word and Excel shipped as buttons on the PDF tab only (the web viewer, the desktop app) and
links there in `cwk serve`, so nobody found them. Every export now sits in one *download ▾*
menu in the top bar of every tab, in both viewers: PDF, Word (.docx), Excel (.xlsx), HTML,
Markdown, plain text, JSON, in that order. The list lives once in
`web/src/lib/download-menu.js` (which `cwk serve` also serves); the server's page writes the
same entries as plain links (`serve/download_menu.rs`, a test compares the two). It is a
`<details>` disclosure: it works without JavaScript in `cwk serve`, and a keyboard opens it
with `Enter`/`Space`. Excel stays listed but greyed out, with the reason as a tooltip and a
*no tables* note, when the document has no spreadsheet or database (the export would fail),
rather than disappearing, so readers learn it exists. `d`, which saved what the tab showed,
now opens the menu with that format focused, so `d` `Enter` does what `d` did and every
other format is one arrow away; the desktop's *File > Save As…* still saves the tab's format.
The PDF tab's Word/Excel buttons and links were removed (the menu replaces them); the other
per-tab links (CSV, pictures, PDF, text, Markdown, JSON, full HTML) stay. Embed mode keeps
the menu, as it keeps the tabs and their downloads.

