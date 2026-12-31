# 0075. Sheets, databases and AppleWorks 6 tables: whole-point objects, cell and box details, hanging-indent tabs, table text order

Status: accepted (2026-12-31). Builds on [ADR 0039](0039-paper-from-the-print-record.md),
[ADR 0044](0044-print-databases-in-their-current-layout.md),
[ADR 0062](0062-spreadsheets-printed-closer-to-appleworks.md),
[ADR 0068](0068-database-headers-picture-text-and-paint-frames.md) and
[ADR 0073](0073-clip-art-libraries.md).

## Context

At `main` `fb9c3ad` (1.1.0) AppleWorks 6's own prints of the public documents (emulator,
ADR 0031) matched our spreadsheets at 50 of 50 page counts, mean layout difference 0.049 and
0.993 of AppleWorks's words in order; databases 44 of 44, 0.041, 0.996. The leftovers, ranked
by their share of the page-weighted gap (pages × layout difference): `Medical CW2DBase` (361
pages × 0.039, 14.1 of the databases' 20.1), `Sales and Marketing Budget` (32 × 0.046),
`Clients Horizons d'Aventures` (20 × 0.048), `Timesheet` (one page, 0.645), `Gradebook`'s text
boxes (4 pages, 0.086), and outside the print comparison the AppleWorks 6 Insert Table file
(LibreOffice `writer__ClarisWorks_6.0.cwk`), the one word-processing file whose text differed
from libmwaw's with no reviewed reason.

## Evidence

Per line, AppleWorks's baseline and line start against ours (`line_offsets.py` on the scored
pages; tools in the branch's tatoine kit), the PostScript's rectangles (`x y w h rF`,
`rC`), and side-by-side pages of AppleWorks above ours.

| Cause | Evidence | Documents |
|---|---|---|
| Database layout objects drawn at fractional positions; AppleWorks truncates every edge to a whole point | layout bounds against the printed `rF` rectangles: truncation matches 32 of 32 objects across and 30 down in `Medical`, 36/35 in `Carnet d'adresses`, 24/24 in `Namen und Adressen` and `Name & Address`; rounding 7 to 18. Before: half of `Medical`'s 10,723 lines 0.75–0.84 points low and right | every database |
| Right-aligned cell text ends 3 points inside the cell; AppleWorks ends it 2 points inside (QuickDraw's right edge is exclusive) | `Sales and Marketing Budget`: `397 399 :M (18040)S`, five 5-point digits ending at 422 in the cell 342–424; left-aligned text starts 3 points in (`41` at 38), as we did. Pooled public lines in Times 10: our numbers 1 point left in 1,386 of 1,700 | 41 spreadsheets |
| A spreadsheet's linked text boxes: what they cannot hold went on to a later page, over the cells | `Gradebook`'s instructions: AppleWorks prints them inside the two boxes only | `Gradebook` |
| A tab in text left of the left indent went to the next half-inch stop; AppleWorks stops at the left indent (hanging indent) | `Gradebook`'s numbered paragraphs (left indent 18, first line −11, no tab stops) print `1. Drag…` with the text at 18; ours at 36 wrapped every list line differently | 6 public word-processing and drawing documents, 13 private |
| Solid white sheet text boxes with a border cover the cells; ours showed the grid through them | `Gradebook`: `1 G 53 130 303 378 rF` before its text. Public sheets: 12 of 12 boxes with a solid white fill and a border print the fill, 0 of 57 boxes with fill pattern 1 (none), 0 of 11 with a coloured fill; without a border 7 of 15 | 7 spreadsheets |
| AppleWorks 6 tables: we read the cells' text in text-zone order before the body; AppleWorks lays them out row by row, as the table's cell list stores them | the file printed in the emulator: rows top to bottom in cell-list order (libmwaw's order too); AppleWorks draws each table's cell boxes last-typed first and the page's text box after the body | 1 public file |

What is not in the file:

- **`Timesheet` prints portrait.** Its print record comes from another driver (`iPrVersion`
  1024, `wDev` 0): the emulator's LaserWriter 8 replaces such records by its defaults (US
  Letter portrait, ADR 0068), and AppleWorks draws the landscape sheet unscaled on the
  portrait page, cut at the right. `Rain Forest Project` (the same driver, landscape) does the
  same; the 60 public landscape records LaserWriter 8 wrote itself (`wDev` 0x0345: 55,
  0x0365: 5) print landscape. Which orientation prints depends on the printer chosen when printing, so we
  keep the file's landscape record.
- **`Clients` and `Dark Side` sit 1 point high now.** Both offsets come from the printer:
  `Clients`' A4 record stores the 841.89-point sheet as 841 and LaserWriter places the page
  31 points down a 842-point page (the record says 30); `Dark Side`'s record is replaced by
  LaserWriter's defaults. Before truncation their half-point fractions hid it.
- **The remaining 0.03–0.05 a page** is under the scorer's own noise: an AppleWorks page
  against itself moved one pixel (half a point) scores 0.022–0.035 (`floor.py`). `Medical`'s
  10,731 matched lines now all start on AppleWorks's baseline and left edge (0.032 a page).
  Multi-digit row labels stay unspread (ADR 0070).

## Decision

1. **Whole-point database objects** (`build/whole_points.rs`): a printed database layout's
   objects are drawn with each edge of their stored bounds truncated to a whole point, then
   moved to their band.
2. **Right-aligned cell text** ends 2 points inside the cell's right edge
   (`table_cell_text::RIGHT_PADDING`); left and centred text keep their 3-point inset.
3. **Sheet text boxes**: text a chain of linked boxes cannot hold is not printed, as in
   drawings (`frames.rs`); a box with a solid white fill and a border paints that fill
   (`frame_items::frame_backdrop`); other fills stay unpainted.
4. **Hanging-indent tabs** (`layout/tabs.rs`): a tab in text left of the paragraph's left
   indent stops at the indent unless an explicit stop comes first. All kinds.
5. **AppleWorks 6 table text** (`layout/table_order.rs`): plain text reads a table's cells
   where the table sits in the body, one cell per line in the cell list's order; the cells'
   graphics zone is not a page root. Page text boxes keep libmwaw's place (before the body),
   which every other document's reading order follows.

## Consequences

Public, against the same goldens (base `fb9c3ad` scored first; same page count, mean layout,
words):

| Kind | Base | After |
|---|---|---|
| Spreadsheet (50) | 50, 0.049, 0.993 | 50, **0.047**, 0.993 (page-weighted gap 12.2 → 11.6) |
| Database (44) | 44, 0.041, 0.996 | 44, **0.036**, 0.996 (gap 20.1 → 17.5; `Medical` 0.039 → 0.032) |
| Word processing and drawings whose PDF changed (16 + 6) | 0.164 and 0.054 | **0.149** and **0.047**, words unchanged |

Better by the bar (layout −0.02 or words +0.01): `Resumé 2` 0.186 → 0.034, `Disaster
Recovery Plan` 0.157 → 0.033, `Fax Cover Sheet 3` 0.130 → 0.068 (words 0.975 → 1.000), `Parent
Letter`, `Resumé 1`, `Brochure`, `ESL Project` 0.061 → 0.036, `Gradebook` 0.086 → 0.065. None
worse; the largest rises are `Dark Side` 0.050 → 0.055 and `Clients` 0.048 → 0.052 (the
printer offsets above) and `Price
List` 0.042 → 0.050 (its 33 lines now all on AppleWorks's baselines; the rise is not
explained). Private: 93 of the 1,368 files' PDFs change (`CWK_NOW` fixed), 39 of them among the
800 AppleWorks printed (all word processing, the tab rule): 0.083 → 0.064 on those, words
0.990 → 0.991, 13 better, none worse; the other 761 printed ones are byte for byte the same. Differential: 321 of 362 files match libmwaw's text (was
320), 357 with the reviewed quirks (was 356); tables, pictures and pages unchanged.

Libraries (ADR 0073's open item): ClarisWorks 5.0 in the emulator made a library entry from
a paint frame and one from a pasted picture of our own (`make_library_art.py`); both decode
as the public files' painting and picture entries do (`library_art_test.rs`), except that our
picture, padded to an even length after its end opcode, is not read as a version 1 PICT.

What is left: `Timesheet` and `Rain Forest Project` (printer-dependent orientation), the
A4 rounding offset, sheet text boxes without a border (7 of 15 print their white fill; no
rule found), version 1 pictures padded after their end opcode, ClarisWorks 4 libraries (no
ClarisWorks 4 in the emulator) and the library palette-state fields.
