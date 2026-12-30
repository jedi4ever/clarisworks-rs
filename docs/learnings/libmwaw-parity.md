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

65 features: **40 done** (9 of them added by the parity work: document summary, cell number
formats, cell alignment, cell fonts, column widths, row heights, list labels, plus date and
time fields; then ADR 0027: superscript / subscript, tab leaders; page-number fields in flowing
text and footnotes at the page bottom completed; ADR 0030 completed cell wrap, double
underline and condensed / extended spacing, and added pattern tiles, rotation and PDF
pictures), **4 partial** (model only or simplified: character styles, record order,
sections in the layout work, wallpapers as their mean colour), **6 missing**,
**3 ours better** (charts since ADR 0051), **8 n/a** (libmwaw reads and drops them), 4 handled in the parallel graphics
and layout work.

Measured with the parity work (public corpus; private set of 1367 AppleWorks 6 files):

| Measure | Before | After |
|---|---|---|
| text matches libmwaw (`make differential`) | 287 / 346 | 298 / 346 |
| tables match `mwaw2csv` (formats applied) | 90 / 92 | 90 / 92 |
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
| `CPRT` (plist copyright/print data), `TNAM`, `MCRO`, `WMBT`, `oBlN`, `BBAR`, `HDNI` | read and skipped (`readCPRT`, `readTNAM`, `readStructZone`) | read: 55–332 / 1367 | n/a (skipped like libmwaw) | – |
| bookmarks (`MARK` `LDOC`) and URL marks (`LURL`) | `readMARKList`, `readBookmark`, `readURL`: read, not emitted (v5: header only) | read: bookmark 36 / 0; url 12 / 0 | **ours better**: `Document.marks` in 49 / 0 files (53 bookmarks, 24 URL links, 361 document links, 54 of them in-document); PDF link annotations, named destinations and outline, HTML `<a href>` / `id`, Markdown `[text](url)` (ADR 0028) | – |
| data links (`DataLink`) | `readDataLinkList`: read, not emitted | read: 327 / 1367 (mostly empty) | n/a | – |
| password / locked documents | not decoded (`WMBT` "crypt password?" note only) | – | n/a | – |
| zone graph, main zone, reading order | `exploreZonesGraph`, `typeMainZones`, `cleanZonesGraph` | all | done (ADR 0014) | – |
| footnotes | `sendFootnote`; emit `openFootnote` | emit: 3 / 46 | **done**: text as libmwaw; PDF/HTML put each note at the bottom of its mark's page under a rule, long notes continue (ADR 0027) | – |
| endnotes | not distinguished (all notes are footnotes) | emit: 0 / 0 | n/a | – |
| page breaks (`0x0b`) | `newPage` | emit: 20 / 453 | done | – |
| column breaks (`0x01`) | `insertBreak(ColumnBreak)` | emit: 3 / 662 | done (layout branch) | – |
| sections: columns, first page, title page, header/footer per section | `readTextSection`, `getMainSection`, `updatePageSpanList` | emit columns: 4 / 741; several sections: 4 / 713; several page spans: 2 / 412 | partial: model done (`TextSection`); column layout in the layout branch | – |
| headers / footers | emit `openHeader` / `openFooter` | emit: 11 / 473 header; 32 / 0 footer | done | – |
| bitmap (painting) documents | `ClarisWksBMParser`, `sendBitmap` | read: 75 / 0 | done (`Document.bitmaps`, PNG) | – |
| presentations: slides, master, notes, titles | `ClarisWksPRParser`, `ClarisWksPresentation` (`readZone1/2`, `sendZone`, `insertSlideNote`) | read `PresentationDef`: 0 / 0 | missing (no file to test with) | L |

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
| outline levels, collapsed / hidden topics | paragraph-run flags (printed only) | read level: 4 / 0; collapsed 0 / 0 | missing (libmwaw does not emit it either) | S |
| named paragraph styles | `getRulerName` (disabled in libmwaw) | read: 332 / 1367 | done (`StyleSheet`, names) | – |
| character styles (`CHAR` list) | `readStyleFonts` | read: 332 / 1367 | partial: records decoded for spreadsheet cells (`Cell.font`); text runs carry their own font | S |
| footnote tokens, merge fields, graphic tokens | `readTokens` | read: 92 / 622 | done | – |
| page number, section number, page count fields | token kind 2; emit `PageNumber` / `PageCount` | emit page number 19 / 536, page count 4 / 0 | **done**: headers/footers, and flowing text and frame chains in PDF/HTML (placeholders filled after pagination, ADR 0027); section number and page in section too; plain text and Markdown empty, as libmwaw's text | – |
| date and time fields (`0x04`, `0x05`) | emit `Date`, `Time` (`%H:%M`) fields | emit date: 18 / 98; time: 0 / 0 | **done**: empty in plain text (as libmwaw); PDF/HTML show the conversion moment (`RenderOptions::now`, ADR 0024) | – |
| text in Symbol font | font converter | font Symbol: 0 / 7 | done (`symbol_char`) | – |
| Zapf Dingbats, Wingdings | font converter tables | font: 0 / 0 | missing (no file uses them) | S |
| linked text frames (chains) | `readTextZoneSize`, `next-frame-name` | emit: 4 / 0 | done (placement branch) | – |
| v6 text extras (`Ksen` list) | `readKSEN` (kerning? printed only) | read: 55 / 1367 | n/a | – |

## Spreadsheets (`ClarisWksSpreadsheet`, `ClarisWksDbaseContent`, `ClarisWksSSParser`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| cells: numbers, text, booleans, errors, blanks | `readRecordSS`, `readRecordSSV1` | emit sheet: 92 / 7 | done (90/92 CSV match) | – |
| formulas (all functions, references, ranges) | `readFormula`, `readCellInFormula` | emit: 59 / 0 | done (6003/6003 decode) | – |
| number formats: general, currency, percent, scientific, fixed, 5 date and 4 time formats; digits, thousands separator, negative in parentheses | `readCellStyles` (`CELL` list), cell style → style → cell format; v1–3 format nibble; `send` | emit currency 18 / 0, percent 20 / 0, date 44 / 0, time 7 / 0, decimals 23 / 0, grouping 9 / 0, boolean 9 / 0; read non-general cell styles: 56 / 0 | **done**: `Cell.format`; CSV, PDF, HTML show `$1,234.00`, `42.53%`, `01/19/98`; `cwk text` writes libmwaw's spelling (text matches 287 → 298) | – |
| horizontal alignment per cell | `CellFormat.m_hAlign` | emit: 47 / 7 | **done**: `CellFormat.alignment`, used by the PDF/HTML table | – |
| wrap, locked | `CellFormat` | wrap: 273 cells in 9 / 0 files | done (ADR 0030): wrapping cells break in their column, others stay on one line; cells clipped; unstored rows grow | – |
| borders per cell | `CellFormat.m_borders` | emit: see graphics2 branch | graphics2 branch | – |
| fill colour, cell font | style → graphic style / font | emit fill 11 / 7, bold 48 / 7 | graphics2 branch (fills); **fonts done**: `Cell.font` from the `CHAR` list, PDF/HTML | – |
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
| record order (record list) | `readRecordList` | read: 44 / 0 | partial (table-row order, as libmwaw exports) | S |
| sort definitions | `DatabaseSortFunction`: printed only | read: 42 / 0 | n/a | – |
| layouts (list, form, report parts) | `readLayout`: printed only; layouts are graphics groups | read: 42 / 0; parts 37 / 0 | n/a (libmwaw sends a table) | L |
| database pictures (`DataPict`) | `readDatabasePictZone`, `sendDatabasePictZone` | read: 2 / 0 | missing | S |

## Graphics (`ClarisWksGraph`, `ClarisWksStyleManager`, `ClarisWksTable`)

| Feature | libmwaw | Evidence | Ours | Effort |
|---|---|---|---|---|
| graphics groups, frames, z-order, page anchoring | `readGroupDef`, `readGroupData` | read: 349 / 1367 | done (ADR 0014) | – |
| rectangles, ovals, round rectangles, arcs, lines, polygons, splines | `readShape`, `readPolygonData` | emit rect 45 / 806, polygon 43 / 740, ellipse 2 / 3; rotated 0 / 0 | done (SVG, PDF); rotation turns the shape about its centre (ADR 0030) | – |
| arrows | line flags | emit: 0 / 636 | graphics2 branch | – |
| fill and line colours, patterns, line widths, shadows | `readGraphStyles`, `readPatternList` | emit pattern 1 / 9; two-colour fills 51 / 14 files, lines 22 / 0 | done (8×8 tiles in PDF and SVG, ADR 0030); file-defined patterns (ids 65+) not read | – |
| wallpapers | `updateWallPaper`, default list of 20 textures | 0 / 0 | partial: libmwaw's mean colour; textures not copied (ADR 0030) | – |
| gradients (`GradientList`) | `readGradientList`, `updateGradient` | emit 3 / 3; read list 17 / 0 | graphics2 branch | – |
| colour palette (`ColorList`) | `readColorList`, default lists | read: 0 / 0 (always the default) | done | – |
| embedded PICT, QuickTime, PostScript, OLE | `readPICT`, `readQTimeData`, `readPS`, `readOLE` | emit pict 71 / 282; read QTIM 0 / 16 (`'PDF '` 0 / 2), PostScript 2 / 0, OLE 0 / 0 | done (OLE: no file; `'PDF '` pictures as vector pages in the PDF, ADR 0030, drawn by hayro elsewhere, ADR 0047) | – |
| bitmaps (painting frames) | `readBitmapColorMap`, `readBitmapData` | read: 75 / 0 | done | – |
| drawing documents, master page, page tiling | `sendPageGraphics`, `findMasterPage` | read: 99 public drawings | done (pages by position) | – |
| embedded drawings / spreadsheets sent as pictures | `canSendGroupAsGraphic`; emit `image/mwaw-odg`, `image/mwaw-ods` | emit: 108 / 1, 14 / 0 | ours better (laid out in place) | – |
| AW6 tables (`TableDef`, `TableCell`, `TableBorders`) | `ClarisWksTable` | read: 0 / 0 | missing (no file uses them) | M |

## Next

Ranked by files that use the feature (public + private) and are still missing or partial:

| Feature | Files (public / private) | Why it is not done yet |
|---|---|---|
| character styles (`CHAR` records) | 332 / 1367 lists, usage unknown | the run's font already carries the effect; useful for DOCX export |
| file-defined fill patterns (`PatternList`, ids 65+) | not counted | `readPatternList` appends them to the 64 defaults; they draw as their plain colour |
| rotated text boxes and pictures | 0 / 0 rotated shapes | libmwaw reads a rotation for shapes only; no evidence of one elsewhere |
| PDF pictures in HTML / Markdown | 0 / 2 | needs a PDF rasteriser; hayro's renderer is permissive but large (ADR 0030) |
| wallpaper textures | 0 / 0 | the application's artwork; mean colours only |
| presentations, AW6 tables, Zapf Dingbats / Wingdings | 0 / 0 | no sample file |
