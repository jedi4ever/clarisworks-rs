# 0068. Database headers, picture text, paint frames and value sizes as AppleWorks prints them

Status: accepted (2026-12-31)

## Context

After ADR 0063 the 44 public databases matched AppleWorks 6's page counts (44 of 44) at a
mean layout difference of 0.045 and 0.993 of its words found in order. The documents left
(`docs/learnings/print-comparison.md`) were `差込データ` (0.741), `Family and Friends List`
(0.593, words 0), `Dark Side` (0.255), `Collection` (0.17 a page), `Making a Presentation`
(0.106) and the stationery introduction layouts. Each was traced in AppleWorks's PostScript
(`/tank/cwk/cwk-emu/goldens/public`) against our render.

## Evidence

| Document | What AppleWorks prints | What we printed |
|---|---|---|
| `Dark Side` | the document's header (a text frame, Helvetica-Bold 12) at the 20-point top margin, baseline 29; the first record below it (baseline 41); 49 records a page | no header (its fallback box in the top margin was too small for the line); records from y 20, 50 a page, so every page after the first started one record early |
| `Sales Report`, `Names and Addresses` | the footer ending at the bottom margin, baseline 753 | the footer below the bottom margin (baseline 774) |
| `Family and Friends List` | its notes layout, a version 2 PICT, as text: `LongText`/`DVText`/`DHText` strings in Helvetica 9 (`:M` and `S` in the PostScript), at the picture's origin plus the `Origin` opcode's shift | the picture through the raster decoder, which rejects its `FontName` opcode (`docs/learnings/oxideav-pict-bug.md`): a grey outline, no words |
| `Collection` and the other introductions | the tool icons, 38 × 38 bitmaps (paint frames) in 21 × 21 frames, at one pixel a point from the frame's corner, cut at the frame | the bitmap scaled into the frame: icons half their size |
| `Making a Presentation` | page 5's first point in Times-Bold 30, page 6's four points in 16, other values in the 24-point field size | every value at 24 (page 6 clipped) |

The styled values of a generation 5 database store their runs after the text: a pad byte to
an even length, a run count and 12-byte runs as in a text zone (`To make handouts`: one run,
30 points; `To view the presentation`: two runs, 16 points). AppleWorks prints the value at the
first run's size; the face stays the field object's (page 6 prints all Times-Bold, where the
second run says plain).

DHText continuing a line: the stored offset is QuickDraw's width of the string before it (94
points for "Notes on this File: ", bold 9), but the LaserWriter draws the next string where
the previous one ended in its own font (81 points), without a `moveto`.

### Print records (not a renderer gap)

Over all 341 public prints, AppleWorks on the emulator's LaserWriter 8 keeps a print record
that LaserWriter 8 wrote (`iPrVersion` 3, `wDev` 0x03xx: 207 printed with their paper and
imageable area; 13 more are Reduce/Enlarge records, ADR 0039's case) and replaces every
record from another driver by its own defaults, US Letter with the imageable area 30, 31 –
582, 761 (109 records whose values differ, all replaced; 12 more already hold those values).
That is why `Dark Side`'s header
and `Collection`'s title print cut at y 31 (their records, from other drivers, store insets
of 18–20 points), and why `差込データ` (a record with 72 × 80 dpi and a 594 × 840 page) and
three other public files print on Letter. The replacement is the page setup of the printer
chosen when printing, not something the file holds: a user with an A4 printer gets A4. Our
output has no printer, so it keeps the document's own page setup and clip; the remaining
difference in these documents is printer-dependent and is left (no rule fitted to the
emulator's printer).

`差込データ` itself prints its Shift-JIS text as Mac Roman in Helvetica (the emulator has no
Japanese system fonts), so its words cannot match ours; the label positions agree (labels at
x 73, values at 154, records 185 points apart). Our page lacks its Japanese glyphs because no
bundled font covers them: a CJK font is a packaging decision, not taken here.

## Decision

1. A database's own header and footer print at the top and bottom of the layout's text area
   (the stored margins), as tall as the frame's stored box or, in files without one, its
   laid-out text; the layout's parts print between them (`build/db_running.rs`).
2. The parser walks every opcode of a version 2 PICT (`picture/pict_walk.rs`, Inside
   Macintosh table A-2; pixel maps end the walk without a result) and reads its text
   (`clarisworks::pict_text`: strings, font, face, size, colour, place). A placed picture
   whose PICT draws text prints that text as a text block over it, in our fonts, a continued
   string at the end of the previous one; its pixels are decoded with the text and `FontName`
   opcodes made inert (`build/picture_text.rs`). Inline pictures and record pictures keep the
   raster as before.
3. A paint frame shows its bitmap at one pixel a point, inside the bitmap's one-pixel border,
   cut at the frame (`build/paint_frame.rs`), in every kind of document.
4. A generation 4–6 styled value prints in its first run's font and size, in the field
   object's face and colour (`Database::value_runs`, `build/db_field_style.rs`).
5. Print records from other drivers are not replaced by LaserWriter 8 defaults (above).

## Consequences

Measured on tatoine against the same goldens, all 341 public documents (main c1aa313
re-scored first):

| Kind | Before: same pages, layout, words | After |
|---|---|---|
| Database (44) | 44, 0.045, 0.993 | 44, **0.041**, **0.996** |
| Drawing (95) | 95, 0.055, 0.983 | 95, **0.053**, 0.983 |
| Spreadsheet (50) | 49, 0.080, 0.989 | unchanged |
| Word processing (151) | 150, 0.083, 0.981 | 150, **0.079**, 0.981 |

61 documents better, none worse by the bar (three drawings +0.003 at most): `Dark Side`
0.255 → 0.050 (words 0.921 → 1.000), `Family and Friends List` 0.593 → 0.199 (words 0 →
1.000), `Making a Presentation` 0.106 → 0.054, 18 introductions about 0.048 → 0.027,
`Collection` 0.170 → 0.150, 12 word-processing letterheads 0.14–0.29 → 0.03–0.28, `Lab
Report` words 0.755 → 0.865, `Lease vs Purchase` 0.333 → 0.260; per document in
`docs/learnings/print-comparison.md` ("Database headers, picture text, paint frames").
Private 800: our PDFs are byte for byte the same as before (no private document has a paint
frame or a database, and none of its pictures of text is a placed picture object), so their
scores cannot move.

Left: `差込データ` (fonts and the emulator's lack of Japanese), the printer-dependent clip in
`Dark Side` and `Collection`, `Medical CW2DBase`'s small per-page font differences (0.039 a
page over 361 pages, most of the remaining page-weighted gap), and line breaks in the
introductions' justified Times text (word-processing metrics, ADR 0040).
