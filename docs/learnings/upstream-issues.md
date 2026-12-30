# Findings to report to other projects

Bugs and gaps found in other projects while building this parser, with evidence, so they can
be reported upstream. **Nothing here has been filed yet**: each one waits for the maintainer
to decide. Add a row whenever a comparison shows another tool is wrong (not just different),
and move it to "Filed" with the issue link once reported.

Status: `draft` (evidence written down), `ready` (issue text written, sample file named),
`filed` (link), `not a bug` (they meant it; kept so nobody reports it again).

## libmwaw (git.code.sf.net/p/libmwaw/libmwaw)

| # | Finding | Evidence | Impact | Status |
|---|---|---|---|---|
| L1 | ClarisWorks 5 `DocHeader` is read at offset 8 of its zone; in the corpus it sits at offset 20 | all 273 v5 corpus files; see [page-setup.md](../format/page-setup.md), DEAD-ENDS "v5 DocHeader prefix" | v5 margins come from the print record instead of the stored margins: different in 267 of 273 files | draft (also found by the graphics work as U1: libmwaw paginates v5 master pages by the print record for the same reason) |
| L2 | A cell-table column zone (`COLM`) whose length exceeds its group markers is rejected, dropping the fields it holds | infinite-mac `ClarisWorks Stationery__Asset Management`: libmwaw prints 10 of 17 database fields; we read all 17 by skipping the zone by its stated length ([tables.md](../format/tables.md), DEAD-ENDS "exact COLM length") | lost database columns | draft |
| L3 | Embedded EPS reported as a PICT picture | infinite-mac `ClarisWorks Stationery__One-Fold BW`: `%!PS-Adobe-2.0 EPSF` data dumped as `PICT-2` ([postscript.md](../format/postscript.md)) | wrong file type for the extracted picture | draft |
| L4 | A second embedded EPS is not extracted at all | infinite-mac `Loan Calculator` (counted as "only us" in [reports/images.md](../../reports/images.md)) | lost picture | draft |
| L5 | `mwaw2csv` writes `Col1..N` as the header line of a database instead of the field names | every database in the corpus ([tables.md](../format/tables.md)) | field names lost in CSV export | draft (may be a converter limitation, not the library) |
| L6 | Database values with flag nibble `0xC` (v5) are left empty | infinite-mac `Event Schedule` dates; part of the 909 "only ours" cells in [reports/tables.md](../../reports/tables.md) | lost dates | draft (confirm the values are right first) |
| L7 | Formulas whose saved result is empty text are printed as `01/01/00` / `00:00:00` | `Expense Report`, `Timesheet` (the 2 tables that differ in [reports/tables.md](../../reports/tables.md)) | spurious dates and times in CSV | draft |
| L8 | Drawing pages (v5) are stretched to the drawing's extent instead of the stored page size | 3 of the 4 page mismatches in [reports/pages.md](../../reports/pages.md) | — | not a bug (likely deliberate, for display) |
| L9 | List levels: left indent reduced by 0.2 in per level | 217 of 3320 rulers ([styles.md](../format/styles.md)) | — | not a bug (likely deliberate) |
| L10 | Master-page text of single-page drawings is sent twice ("Page of" printed twice) | Butterfly, Busy Bees, Calculator Slide, Paper and Pencil 1 (dexvert/infinite-mac drawings): content fits one page with either page height, libmwaw still sends a second page; DEAD-ENDS "Page count from the print record" | duplicated header text in text output; 4 drawings stay "Contained" | draft (cause not found) |
| L12 | A linear gradient with a focus between 0.05 and 0.95 gets its stops mirrored (the last colour at both ends; the code is marked \"checkme\") | built-in gradient 24 (focus 0.854, black/red/yellow): stops yellow 0, black 0.073, red 0.573, yellow 1; the application's own preview of private 0977 shows black at the bottom and yellow only at the top ([graphics.md](../format/graphics.md), Gradients) | wrong gradient colours in converted drawings | draft (one preview so far) |
| L13 | A date cell whose value has a time of day is written as the nearest day, not the day | `=NOW()` in infinite-mac `Direct Mail Analysis` (row 11, column H) and `Financial Statement Analysis`: value 34156.953 (1997-07-07 22:52) printed `07/08/97` | dates one day late in CSV and text output | draft |
| L11 | Text inside groups drawn as generated pictures is left out of the text output | "Letter Apology" and others ([graphics.md](../format/graphics.md), `layout/picture_rules.rs`) | real text missing from `mwaw2text` | not a bug (deliberate: the group becomes one picture) |
| L14 | `DSET::updateChildPositions` puts an object whose bottom edge lies exactly on a page break, and that is shorter than a tenth of a page, on the next page | 46 private AppleWorks 6 word-processing files: the last column region of a two-column section ends on the break, and the document's stored page count has no page for it ([graphics.md](../format/graphics.md), ADR 0029) | one extra (nearly empty) page | draft (no public sample yet) |
| L15 | AppleWorks 6 page size taken from the `DocHeader`; AppleWorks prints on the print record's paper (`rPaper`) when they differ | teacurran `lorem_5.0v1_win-6.2.9_osx.cwk` and `brownfoxstyle_5.0v1_win-6.2.9_osx.cwk`: portrait `DocHeader`, landscape record; AppleWorks 6 prints them landscape in the emulator, libmwaw gives a portrait 8.5 × 11 in page span. Private: 63 of 64 v6 documents whose `DocHeader` (mostly A4) and record (Letter) disagree printed on the record's paper ([page-setup.md](../format/page-setup.md), ADR 0039); byte experiment: dexvert `CSTReferralForm.cwk` with the `DocHeader` patched to 595 × 842 gives an 8.26 × 11.69 in span, the record still Letter | wrong paper or orientation in converted documents | draft |
| L16 | A database multimedia field's picture id is looked up as a 0-based `DataPict` entry index; the ids count from 1 | infinite-mac `ClarisWorks Stationery__Product Brochure`: records valued 1–4 (binoculars, poster, boots, sunglasses) are entries 0–3 by their pictures; libmwaw would attach entry *n* to the record valued *n* (`sendDatabasePictZone`), so each record gets the next entry's picture (the sunglasses record the unused tent) ([database.md](../format/database.md), Record pictures) | wrong picture in every multimedia cell | draft |

## oxideav-pict (github.com/OxideAV/oxideav-pict, MIT)

| # | Finding | Evidence | Impact | Status |
|---|---|---|---|---|
| P1 | `FontName` opcode (`$002C`): data length read as including the length word (expects `5 + nameLength`); files store `3 + nameLength`, always `00 2c 00 0c 00 15 09 Helvetica` | 7 corpus pictures fail with `fontName nameLength 9 exceeds remaining 7 bytes`; patching 12 -> 14 makes all 7 decode | 7 pictures exported as `.pct` instead of PNG | ready: [oxideav-pict-bug.md](oxideav-pict-bug.md) |
| P2 | `no PICT picture record at offset 0 or 512` | `ClarisWorks Stationery__One-Fold BW/PICT-2` | — | not a bug (the data is EPS, see L3) |
| P4 | Extended version 2 header resolution ignored: high-resolution pictures are cropped to the 72-dpi frame. The canvas is the 72 dpi `picFrame`, but the opcodes are in the header's source rectangle (native resolution), so only the top-left part is drawn, enlarged; with nothing inside the frame `decode` fails with `NoRaster`. QuickDraw maps the source rectangle onto the frame (Imaging With QuickDraw A-22). Minimal case: frame 2x2, source rect 4x4 (144 dpi), `PaintRect (2,2,4,4)` -> `NoRaster`, expected a 2x2 (or 4x4) image red in the bottom-right | private set: 1,140 of 1,613 v2 pictures in 258 files (990 at 200 dpi), e.g. 1225, 0557; test `decodes_extended_pictures_at_their_source_resolution` | photos and maps cropped and 1.5–3x too large | draft; worked around in `picture_source.rs` (frame rewritten to the source rectangle before decoding) |
| P3 | A `$8200` QuickTime image whose codec has no decoder (here `'tiff'`) yields an opaque black canvas instead of an error or the picture's erase colour | 125 private AppleWorks 6 pictures (uncompressed TIFF inside `$8200`, after an `EraseRect` of the frame) decoded to solid black | photos looked like black squares; worked around with a caller `'tiff'` decoder ([pictures.md](../format/pictures.md)) | to check: could be intended "undrawn" output |
| P4 | QuickTime-compressed PICT opcodes: `$8200` (`CompressedQuickTime`) images are only decoded for `'raw '`; other codecs (`'tiff'`, `'jpeg'`) need a caller decoder and otherwise render black (see P3); `$8201` (`UncompressedQuickTime`) not supported | private set: 178 `$8200` pictures in 52 files (125 `'tiff'` in 40, 53 `'raw '` in 12); 0 `'jpeg'`, 0 `$8201` (`docs/format/pictures.md`) | 125 photos black before our `'tiff'` decoder; we also plug in `'jpeg'` | draft: feature request (built-in `'tiff'`/`'jpeg'` decoders, an error instead of a black canvas) |

## fmptools (github.com/evanmiller/fmptools, MIT)

Tracked in the FileMaker project's own list (`docs/learnings/upstream-issues.md` in
`filemaker-rs`): one unexplained `fmp2json` failure (`FAQ-Spinner Data`, a valid file) and four
`HACKING` documentation errors, ready to file. The other three `Error code: 8` files turned out
to be invalid test copies (not a bug).
