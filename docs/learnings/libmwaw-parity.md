# Feature parity with libmwaw (ClarisWorks / AppleWorks)

What libmwaw's ClarisWorks code reads and what it sends to the document, against what
clarisworks-rs does. Gone through file by file (`ClarisWks*.cxx` in libmwaw 0.3; read for facts
only, ADR 0002). The counts say how many files use a feature, measured with
`tools/research/libmwaw_census.py`: it runs libmwaw's full-debug `mwaw2raw` on every file and
looks for the feature in what libmwaw emits (its librevenge calls, `emit:` below) or in the
zones it reads (`main-1.ascii`, `read:` below).

- **public**: the 349 corpus files (generations 1–6, mostly ClarisWorks 5).
- **private**: a private set of 1367 real AppleWorks 6 documents (counts only).

Status: **done** (we read it and show it where it shows), **partial**, **missing**, **ours
better** (we decode or show more than libmwaw), **n/a** (libmwaw reads it but does nothing with
it, or no file uses it). Effort: S (hours), M (a day), L (days).

## Status at a glance

65 features: **52 done** (9 of them added by the parity work: document summary, cell number
formats, cell alignment, cell fonts, column widths, row heights, list labels, plus date and
time fields; then ADR 0027: superscript / subscript, tab leaders; page-number fields in flowing
text and footnotes at the page bottom completed; ADR 0030 completed cell wrap, double
underline and condensed / extended spacing, and added pattern tiles, rotation and PDF
pictures; ADR 0052 completed character styles, sections, record order, `KSEN`, and added
database pictures, Zapf Dingbats / Wingdings and AppleWorks 6 tables; the graphics work's
cell borders, cell fills, arrows and gradients, checked against the code and tests in the
table-parity work; ADR 0059 added presentations), **1 partial** (wallpapers as their mean
colour, by decision), **1 missing** (outline collapse: libmwaw does not emit it either; reason
in its row), **5 ours better** (saved preview, bookmarks and links, embedded drawings and
sheets laid out in place, charts since ADR 0051, clip-art libraries since ADR 0073), **7 n/a** (libmwaw reads and drops them). No
file uses the partial or missing features. Before ADR 0052: 40 done, 5 partial, 5 missing,
8 n/a.

Spreadsheet and database text: every remaining difference from libmwaw's text is a libmwaw
bug, reviewed file by file against AppleWorks's own prints
([table-parity.md](table-parity.md)); `make differential` reports raw and adjusted counts.

Measured with the parity work (public corpus; private set of 1367 AppleWorks 6 files):

| Measure | Before | After |
|---|---|---|
| text matches libmwaw (`make differential`) | 287 / 346 | 306 / 346 (342 with the 36 reviewed libmwaw quirks) |
| tables match `mwaw2csv` (formats applied) | 90 / 92 | 90 / 92 (the other 2 are libmwaw quirks, L7) |
| pictures found by both / pages matching | 143 / 341 | 143 / 341 |
| files with a document summary (ours = libmwaw) | – | 281 / 132 |
| files with list labels (ours = libmwaw) | – | 15 / 9 |
| spreadsheet widths / heights equal to libmwaw's | – | 50 of 50 / 49 of 50 |
| private visual score (`tools/visual`, page 1 vs saved preview) | 1128 / 1364 | 1131 / 1364 |

## Document level (`ClarisWksDocument`, the `*Parser` files)

| Feature | libmwaw | Evidence (public / private) | Ours | Effort |
|---|---|---|---|---|
| file header, generation, document kind | `checkHeader` | read: all | done | – |
| page size, margins, page count (DocHeader, DocInfo, PrintInfo) | `readDocHeader`, `readDocInfo`, `readPrintInfo`; emit page span | read: 349 / 1367 | done (341/345 page setups match) | – |
| document summary: title, category, description, author, version, keywords | `readDSUM` (in the header for v4–6, `DSUM` entry otherwise); emit `setDocumentMetaData` | emit any: 281 / 132; title 259 / 0; author 131 / 132; keywords 72 / 0 | **done**: `Document.summary` in 281 / 132 files (the same as libmwaw); `cwk info`, PDF info, HTML `<head>` | – |
| end table (`ETBL`), zone list | `readEndTable`, `readZone` | read: 332 / 1367 | done | – |
| saved preview (`SNAP`) | `readSNAP` (debug picture) | read: 55 / 1367 | ours better (`Picture::Preview`, used by tools/visual) | – |
| clip-art libraries (`CWLi`, File > Library) | not read: `checkHeader` refuses them (0 of 54 open) | 54 public files, 1,173 entries / 0 private | **ours better** (ADR 0073, `docs/format/libraries.md`): `Document.library` with named entries in all 54; contact-sheet PDF/HTML/SVG, one SVG per entry, names and text in `cwk text`, Markdown gallery. Not in the differential (no libmwaw output) | – |
| `CPRT` (plist copyright/print data), `TNAM`, `MCRO`, `WMBT`, `oBlN`, `BBAR`, `HDNI` | read and skipped (`readCPRT`, `readTNAM`, `readStructZone`) | read: 55–332 / 1367 | n/a (skipped like libmwaw) | – |
| bookmarks (`MARK` `LDOC`) and URL marks (`LURL`) | `readMARKList`, `readBookmark`, `readURL`: read, not emitted (v5: header only) | read: bookmark 36 / 0; url 12 / 0 | **ours better**: `Document.marks` in 49 / 0 files (53 bookmarks, 24 URL links, 361 document links, 54 of them in-document); PDF link annotations, named destinations and outline, HTML `<a href>` / `id`, Markdown `[text](url)` (ADR 0028) | – |
| data links (`DataLink`) | `readDataLinkList`: read, not emitted | read: 327 / 1367 (mostly empty) | n/a | – |
| password / locked documents | not decoded (`WMBT` "crypt password?" note only) | – | n/a | – |
| zone graph, main zone, reading order | `exploreZonesGraph`, `typeMainZones`, `cleanZonesGraph` | all | done (ADR 0014) | – |
| footnotes | `sendFootnote`; emit `openFootnote` | emit: 3 / 46 | **done**: text as libmwaw; PDF/HTML put each note at the bottom of its mark's page under a rule, long notes continue (ADR 0027) | – |
| endnotes | not distinguished (all notes are footnotes) | emit: 0 / 0 | n/a | – |
| page breaks (`0x0b`) | `newPage` | emit: 20 / 453 | done | – |
| column breaks (`0x01`) | `insertBreak(ColumnBreak)` | emit: 3 / 662 | done (layout branch) | – |
| sections: columns, first page, title page, header/footer per section | `readTextSection`, `getMainSection`, `updatePageSpanList` | emit columns: 4 / 741; several sections: 4 / 713; several page spans: 2 / 412 | **done**: columns and section page breaks in the layout, section page numbers; title pages print no header/footer and each section's pages use its own header and footer zones, left-page zones on even pages (ADR 0052) | – |
| headers / footers | emit `openHeader` / `openFooter` | emit: 11 / 473 header; 32 / 0 footer | done | – |
| bitmap (painting) documents | `ClarisWksBMParser`, `sendBitmap` | read: 75 / 0 | done (`Document.bitmaps`, PNG) | – |
| presentations: slides, master, notes, titles | `ClarisWksPRParser`, `ClarisWksPresentation` (`readZone1/2`, `sendZone`, `insertSlideNote`) | read `PresentationDef`: 0 / 0 in the corpora; AppleWorks 6's 6 presentation templates (15 slides, decoded on the emulator host, not committed) and 9 synthetic documents made in AppleWorks 6 by GUI driving (`guest/make-slides.applescript` + `make_slides.py`) | **done** (ADR 0059, `docs/format/presentations.md`): `Document::presentation` (background and master zones, master slides, slides in show order with names, notes pages); one page per slide with the background underneath, clipped to the slide as AppleWorks prints (print comparison: templates 15 of 15 pages, layout 0.131, words 0.985; synthetic 11 of 11 pages, layout 0.007, words 1.000); notes pages behind `--slide-notes`; text equal to `mwaw2text` on all templates and synthetic documents (its `##### Page N #####` lines aside); Markdown `## Slide N: name` per slide. Not read: transitions, the notes page's slide thumbnail | – |

## Text (`ClarisWksText`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| text, character runs (font, size, colour) | `readFonts`, `readFontAndPos` | read: 316 / 1363 | done | – |
| bold, italic, underline, strike, outline, shadow | face bits 0x1–0x80 | emit bold 212 / 1020, italic 89 / 460, underline 57 / 129, strike 1 / 0; outline, shadow 0 / 0 | done (outline and shadow as hollow letters, ADR 0030) | – |
| superscript / subscript | face bits 0x100–0x800 | emit: 4 / 21 | **done**: PDF/HTML raise or lower the run (0x100/0x200 by 20 %, 0x400/0x800 by 33 % at 58 % size) and the line makes room (ADR 0027) | – |
| double underline, condensed / extended letter spacing | face bits 0x2000, 0x20, 0x40; v6 second face word 0x1, 0x2, 0x20 | runs: condensed 23 / 1700 (3 / 255 files), extended 56 / 18 (8 / 12 files), double underline 0 / 0 | done (ADR 0030): letter spacing ±1 pt, measured; two underline bars; `CharRun.line_face`; private stored page count 1202 → 1213 | – |
| paragraph rulers: alignment, indents, spacing, tabs | `readParagraph` | read: 349 / 1367 | done | – |
| tab leaders | tab flags | emit: 1 / 0 | **done**: PDF/HTML repeat the leader (dots, dashes, underscores) from the tab up to the text | – |
| list labels: bullet, diamond, checkbox, Harvard, legal, A., a., 1., I., i., leader | ruler label type and level (v4–6), `updateListLevel`; emit list levels | read: 15 / 9 (bullet 12 / 9, numbered 9 / 6); emit ordered 5 / 0, unordered 9 / 0 | **done**: `Ruler.list` (15 / 15 files as libmwaw); labels in PDF/HTML; plain text without labels, as libmwaw | – |
| outline levels, collapsed / hidden topics | paragraph-run flags (printed only) | read level: 4 / 0; collapsed 0 / 0 | missing: libmwaw emits neither; labelled paragraphs already carry their level (`Ruler.list`); no file has a collapsed topic. AppleWorks 6 exposes a paragraph's outline level to AppleScript (`pLvl`), so synthetic files can decode the run flags when a document needs them | S |
| named paragraph styles | `getRulerName` (disabled in libmwaw) | read: 332 / 1367 | done (`StyleSheet`, names) | – |
| character styles (`CHAR` list) | `readStyleFonts` | read: 332 / 1367 | **done** (ADR 0052): `StyleSheet::characters` (font, face, size, colour, mask of set attributes, uses, free slots); styles' parents (`StyleDef::parent_id`, `chain`, cycle and depth limits); runs keep their style (`CharRun::style`); 9,766 of 9,785 public runs equal their style, the rest only replace a font id outside the font table | – |
| footnote tokens, merge fields, graphic tokens | `readTokens` | read: 92 / 622 | done | – |
| page number, section number, page count fields | token kind 2; emit `PageNumber` / `PageCount` | emit page number 19 / 536, page count 4 / 0 | **done**: headers/footers, and flowing text and frame chains in PDF/HTML (placeholders filled after pagination, ADR 0027); section number and page in section too; plain text and Markdown empty, as libmwaw's text | – |
| date and time fields (`0x04`, `0x05`) | emit `Date`, `Time` (`%H:%M`) fields | emit date: 18 / 98; time: 0 / 0 | **done**: empty in plain text (as libmwaw); PDF/HTML show the conversion moment (`RenderOptions::now`, ADR 0024) | – |
| text in Symbol font | font converter | font Symbol: 0 / 7 | done (`symbol_char`) | – |
| Zapf Dingbats, Wingdings | font converter tables | font: 0 / 0 | **done**: Apple's Zapf Dingbats table and the Unicode Wingdings equivalents, in plain text, Markdown, PDF and HTML (synthetic tests; no file uses them) | – |
| linked text frames (chains) | `readTextZoneSize`, `next-frame-name` | emit: 4 / 0 | done (placement branch) | – |
| v6 text extras (`Ksen` list) | `readKSEN` (kerning? printed only) | read: 55 / 1367 | **done**: `StyleSheet::ksen` (line kind, alignment, lines; every corpus record plain); used for AppleWorks 6 tables | – |

## Spreadsheets (`ClarisWksSpreadsheet`, `ClarisWksDbaseContent`, `ClarisWksSSParser`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| cells: numbers, text, booleans, errors, blanks | `readRecordSS`, `readRecordSSV1` | emit sheet: 92 / 7 | done (90/92 CSV match) | – |
| formulas (all functions, references, ranges) | `readFormula`, `readCellInFormula` | emit: 59 / 0 | done (6003/6003 decode) | – |
| number formats: general, currency, percent, scientific, fixed, 5 date and 4 time formats; digits, thousands separator, negative in parentheses | `readCellStyles` (`CELL` list), cell style → style → cell format; v1–3 format nibble; `send` | emit currency 18 / 0, percent 20 / 0, date 44 / 0, time 7 / 0, decimals 23 / 0, grouping 9 / 0, boolean 9 / 0; read non-general cell styles: 56 / 0 | **done**: `Cell.format`; CSV, PDF, HTML show `$1,234.00`, `42.53%`, `01/19/98`; `cwk text` writes libmwaw's spelling (text matches 287 → 298) | – |
| horizontal alignment per cell | `CellFormat.m_hAlign` | emit: 47 / 7 | **done**: `CellFormat.alignment`, used by the PDF/HTML table | – |
| wrap, locked | `CellFormat` | wrap: 273 cells in 9 / 0 files | done (ADR 0030): wrapping cells break in their column, others stay on one line; cells clipped; unstored rows grow | – |
| borders per cell | `CellFormat.m_borders` | read: bordered cells in 43 / 0 spreadsheets (ours) | **done**: `CellFormat::borders` (`CELL` byte 13: left 1, top 2, right 4, bottom 8); 1-point lines on exactly those sides in PDF, HTML and SVG (`build/table_borders.rs`; test `right_aligned_text_runs_left_over_empty_cells_and_borders_are_drawn`), as the emulator prints `Break-Even Analysis`'s ruled rows | – |
| fill colour, cell font | style → graphic style / font | emit fill 11 / 7, bold 48 / 7 | **done**: fills from the cell style's graphic style (`Document::cell_fill`, `build/table_fills.rs`, drawn under the grid, rows grown for fill-only cells; tests `cells_keep_their_style_and_resolve_its_fill`, `a_filled_cell_gets_a_rectangle_before_the_table`); fonts: `Cell.font` from the `CHAR` list; both in PDF, HTML and SVG | – |
| column widths | `SpreadsheetCol` (256 bytes in the zone) | emit non-default widths: 92 / 7 | **done**: `Spreadsheet.column_widths` (equal to libmwaw in 50 / 50), PDF/HTML | – |
| row heights | `readRowHeightZone` | emit non-default heights: 42 / 0 | **done**: `Spreadsheet.row_heights` (49 / 50 equal, 1 hidden-row difference), PDF/HTML, hidden rows left out | – |
| `SpreadsheetZone1` (row/column pairs), `SpreadsheetZone2` | read, meaning unknown | read: 43 / 0, 65 / 7 | n/a | – |
| charts | `readChartData`: skipped ("not implemented") | read: 11 / 0 | **ours better** (ADR 0051): series, scale, styles, title, legend decoded; bar, stacked, line, scatter and pie plots drawn in every writer (pictograms as bars) | – |

## Databases (`ClarisWksDatabase`, `ClarisWksDbaseContent`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| field directory, kinds, calculation result kinds | `readFields` | read: 44 / 0 | done | – |
| default values, value lists (choices), formulas | `readDefaults` | read: 39 / 0 | done | – |
| records (text, numbers, dates, times, checkboxes, pop-ups, radio) | `readRecordDB`, `setDatabaseFormats` | read: 44 / 0 | done | – |
| record order (record list) | `readRecordList` | read: 44 / 0 | **done**: `Database::record_order` prints the listed records in their order (ADR 0044); CSV keeps the table-row order libmwaw exports | – |
| sort definitions | `DatabaseSortFunction`: printed only | read: 42 / 0 | n/a | – |
| layouts (list, form, report parts) | `readLayout`: printed only; layouts are graphics groups | read: 42 / 0; parts 37 / 0 | n/a (libmwaw sends a table) | L |
| database pictures (`DataPict`) | `readDatabasePictZone`, `sendDatabasePictZone` | read: 2 / 0 | **done** (ADR 0052): `Database::record_pictures` (7 public entries, 4 of them padded PICTs the picture scan missed); ids count from 1 (libmwaw is one off, L16); drawn in layouts' multimedia fields | – |

## Graphics (`ClarisWksGraph`, `ClarisWksStyleManager`, `ClarisWksTable`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| graphics groups, frames, z-order, page anchoring | `readGroupDef`, `readGroupData` | read: 349 / 1367 | done (ADR 0014) | – |
| rectangles, ovals, round rectangles, arcs, lines, polygons, splines | `readShape`, `readPolygonData` | emit rect 45 / 806, polygon 43 / 740, ellipse 2 / 3; rotated 0 / 0 | done (SVG, PDF); rotation turns the shape about its centre (ADR 0030) | – |
| arrows | line flags | emit: 0 / 636 | **done**: `GraphicStyle::arrows` (zone-type bits 0x40 start, 0x80 end); a filled head in the line colour that grows with the pen, turned with the shape, in PDF, HTML and SVG (`build/arrows.rs`; test `a_line_with_an_end_arrow_gets_a_filled_head_at_its_end`); libmwaw sends a generic plain arrow | – |
| fill and line colours, patterns, line widths, shadows | `readGraphStyles`, `readPatternList` | emit pattern 1 / 9; two-colour fills 51 / 14 files, lines 22 / 0 | done (8×8 tiles in PDF and SVG, ADR 0030); file-defined patterns (ids 65+) not read | – |
| wallpapers | `updateWallPaper`, default list of 20 textures | 0 / 0 | partial by decision (ADR 0030, ADR 0052): libmwaw's mean colour; the textures are the application's artwork, not stored in the file, and no file uses one | – |
| gradients (`GradientList`) | `readGradientList`, `updateGradient` | emit 3 / 3; read list 17 / 0 | **done**: the 32 built-in gradients and the document's own list (`style/gradient.rs`, `gradient_defaults.rs`, `Document::gradient`); linear and radial fills as PDF shadings and SVG gradients, rectangular ones as radial (tests `gradient_test.rs`, `gradient_render_test.rs`, `gradient_fill_test.rs`); stops of focused linear gradients as the application previews them, where libmwaw mirrors them (L12) | – |
| colour palette (`ColorList`) | `readColorList`, default lists | read: 0 / 0 (always the default) | done | – |
| embedded PICT, QuickTime, PostScript, OLE | `readPICT`, `readQTimeData`, `readPS`, `readOLE` | emit pict 71 / 282; read QTIM 0 / 16 (`'PDF '` 0 / 2), PostScript 2 / 0, OLE 0 / 0 | done (OLE: no file; `'PDF '` pictures as vector pages in the PDF, ADR 0030, drawn by hayro elsewhere, ADR 0047) | – |
| bitmaps (painting frames) | `readBitmapColorMap`, `readBitmapData` | read: 75 / 0 | done | – |
| drawing documents, master page, page tiling | `sendPageGraphics`, `findMasterPage` | read: 99 public drawings | done (pages by position) | – |
| embedded drawings / spreadsheets sent as pictures | `canSendGroupAsGraphic`; emit `image/mwaw-odg`, `image/mwaw-ods` | emit: 108 / 1, 14 / 0 | ours better (laid out in place) | – |
| AW6 tables (`TableDef`, `TableCell`, `TableBorders`) | `ClarisWksTable` | read: 0 / 0 in the corpora; synthetic: 4 documents made in AppleWorks 6 (`guest/make-tables.applescript`) | **done** (ADR 0052): `Document::aw6_tables` (size, cells, borders, cell text zones); drawn inline with fills, border lines and cell text; `KSEN` line kinds and vertical alignment not drawn (no sample) | – |

## Next

Ranked by files that use the feature (public + private) and are still missing or partial:

| Feature | Files (public / private) | Why it is not done yet |
|---|---|---|
| file-defined fill patterns (`PatternList`, ids 65+) | not counted | `readPatternList` appends them to the 64 defaults; they draw as their plain colour |
| rotated text boxes and pictures | 0 / 0 rotated shapes | libmwaw reads a rotation for shapes only; no evidence of one elsewhere |
| outline collapse | 0 / 0 | no file; libmwaw does not emit it |
| wallpaper textures | 0 / 0 | the application's artwork; mean colours only (by decision) |
