# Database layouts and printing

How a ClarisWorks/AppleWorks database prints: in its **current layout**, not as a table.
Parser: `crates/clarisworks/src/table/db_layout.rs`, `layout_field.rs`, `db_print.rs`,
`db_summary.rs`; renderer: `crates/clarisworks-render/src/build/db_items.rs`, `db_pages.rs`,
`db_field.rs`, `db_widgets.rs`, `db_clip.rs`. Decision: [ADR 0044](../adrs/0044-print-databases-in-their-current-layout.md).
Field directory, values and the cell table: [`tables.md`](tables.md). All integers big-endian.

Sources: **libmwaw** debug dumps used as a black box (`mwaw2raw` entries `DatabaseLayout`,
`DatabaseDef`, `DatabaseListUnkn3`, `GroupDef` with `BOX(database)`; `tools/research/dump_one.sh`),
**corpus** byte experiments on the 44 public databases (generations 1, 2 and 5; none of
generation 4 or 6), and **AppleWorks 6's own prints** of them in the emulator (ADR 0031): the
PostScript and its words are the truth for every meaning below.

## Lists after the cell table

Right after the cell table (`CTAB` length word + length) come, each a list zone
(`ClarisWksStruct` header: length, count, a word, entry size, header size, a word):

1. **Layout ids**: 4-byte entries (memory handles); the count is the number of layouts.
2. Per layout, its **part zone** (below), then its **field list** (6-byte entries; the last
   byte is a field index; not needed for printing).
3. The **record list** (10-byte extra header): 4-byte entries in generations 1–3 (row, flags),
   16 in generation 5 (row, flags, record id, two dates). The first word is the record's
   cell-table row; the list order is the order AppleWorks prints, and only the listed records
   print (the found set): public `Cash Receipts` has 17 rows in its cell table and 11 listed,
   `Membership Database` 8 and 4 (2 pages of 2), `Recipes CWK` 5 and 1.

All 44 public databases decode (libmwaw's own reader stops in 3 of them: `Asset Management`
keeps 16 bytes after its part entries, which the length word skips; `Ladies.db` and
`notsort.db` lose sync earlier in libmwaw).

## Layout part zone

| Header offset | Size | Field |
|---|---|---|
| 0 | 4 | graphics zone id of the layout's objects (low word) |
| 4 | 2 | records across (labels layouts 2 or 3, else 1) |
| 6 | 2 | label width (points; `Liste d'envois`: 288) |
| 8 | 4 | flags, not decoded |
| 12 | 32 | name, Pascal string |
| 44 | … | a handle; then body, header and footer heights and four margins (the document's in form layouts, label spacing in label layouts); generation 5 adds the layout's index |

Header size 62 (generation 1), 70 (2), 76 (5). Entries, 6 bytes (generations 1–3) or 8 (5),
are the parts in stored order, which is top to bottom:

| Entry offset | Size | Field |
|---|---|---|
| 0 | 1 | kind: 1 header, 2 leading grand summary (not in the corpus), 3 leading sub-summary, 4 body, 5 trailing sub-summary, 6 trailing grand summary, 7 footer |
| 1 | 1 | a sub-summary's sort field (field index; `Sales Report`: 4 = Category); flags otherwise |
| 2 | 2 | part number |
| 4 | 2 | height in points |

A part's objects are the graphics-zone objects whose top lies in it, layout y counted from
the first part's top (public `Clients Horizons d'Aventures`: header 0–179 holds the logo and
title, body 179–472 the field boxes).

## The current layout

The database `DSET` zone ends with window records; the last copy in its header, at **+72**
from the tag when the zone header is 88 bytes (generations 1–3) and **+96** when it is 122
(generation 5), starts with the current layout's index (`Database::current_layout`). Public
prints: 38 documents print layout 0 and store 0; `Checkbook and Ledger` stores 7 and prints
"Notes on this file", `Family and Friends List` 3 ("Notes on this File"), `Medical CW2DBase`
1 ("Card"), `Ladies.db` and `notsort.db` 1 ("Summary"). The word after it (generation 2: 12,
13, 15; generation 5: 3, 4) is not decoded; no public database prints in List view, so its
List-mode flag (if it is one) is not known.

## Field objects

A database field object is graphics record type 10 (generation 1: 13), `ObjectKind::DatabaseField`;
its type-specific bytes (from +30, generation 1 +28) name the field and how it prints
(`LayoutField`, `read_layout_fields`):

| Generation | Offset | Field |
|---|---|---|
| 1–3 | 0 | format word: high byte = alignment nibble (4 centre, 8 right, 0 general) and the format code (as a v1–3 spreadsheet cell); low byte = digits (high nibble), 0x08 thousands, 0x04 parentheses |
| 1–3 | 2 | field index |
| 1–3 | 4 | font number, face, size, colour index (a character run without its position) |
| 5 | 0 | field index |
| 5 | 10 | style lookup id: the style's `CELL` record gives the format and alignment, its `CHAR` record the font (as for spreadsheet cells, `styles.md`) |

Evidence: `Clients Horizons d'Aventures` prints the spending field (word `0x4108`) as
`$3,190` centred and the trips field (`0x4020`) as `29` centred; `Sales Report`'s total
(`0x8120`) as `$68.85` right-aligned; fonts and sizes match the PostScript (`Palatino-Bold 14`,
`Helvetica 10`). Generation 6 records are not decoded (no public or private database).

## How AppleWorks prints a layout

From the PostScript of the 44 public prints (`docs/learnings/print-comparison.md`):

- **Origin**: the layout's top-left corner sits at the stored top and left margins, not
  widened to the printer's imageable area (`Cash Receipts` stores a top margin of 0 and prints
  from the paper's top; its title above the imageable area is lost), or at the margins the
  `DocHeader` stores a second time (+22) when larger (`Clients`: 36/32, then 43/43).
- **Pages**: the header part at the top of each page, the footer part at the bottom, between
  them the leading grand summary (first page), then per record its leading sub-summaries when
  the sort field's value starts a group, the body, the trailing sub-summaries when the group
  ends; the trailing grand summary after the last record. A part moves to the next page when
  it would cross the footer, but each page takes at least one (`Making a Presentation`:
  header + body + footer is 3 points taller than the page; one slide per page). A header
  taller than the page (the stationery's introduction layouts, 802–1018 points) prints the
  first page only, whatever the record count.
- **Clipping**: each part prints inside its own band; an object reaching into later parts
  prints in each, cut to the band (`Membership Database`'s gradient backdrop shows in the
  header and behind every record; `Sales Report`'s column rules run through every row).
- **Whole points**: every layout object is drawn with each edge of its stored fixed-point
  bounds truncated to a whole point (`16.012`–`231.734` fills 16–231): the printed `rF`
  rectangles match truncation for 32 of 32 objects across and 30 down in `Medical
  CW2DBase`, 36/35 in `Carnet d'adresses`, 24/24 in `Namen und Adressen` and `Name &
  Address` (rounding: 7 to 18). Values and labels then start on AppleWorks's baselines (ADR
  0075).
- **Field boxes**: the object's fill and border as stored; the value from the box's top-left
  corner (no inset), in the object's font, format and alignment (but see "Field fonts"),
  wrapped inside the box; a value longer than the box prints every line, clipped at the
  box's bottom (the next line's top shows). Dates in a general format print `m/d/yy`, times `h:mm AM`.
  Checkboxes print an 11-point box at the corner (crossed when set) and the field's name 16
  points right; pop-up menus print the field's name, then the choice in a box with a
  one-point shadow; both with the baseline 10 points below the top.
- **Summaries**: a summary field shows its formula over the group (`SUM`, `COUNT`,
  `AVERAGE`, `MIN`, `MAX` of a field, and arithmetic on them; `Sales Report`: eight
  "Total for Category" rows and the grand total `$535.15`); other fields in a summary part
  show the group's first record.
- **Text frames** (labels) are laid out in their frame; their fill is painted unless white
  (white frame fills are not painted over the shapes behind them in `Clients`; the grey label
  boxes of `Personnel Record` are), their border when it has a width.
- **Record pictures**: a multimedia field draws its record's picture (below) at its natural
  size, shrunk to fit the box, from the box's top-left corner (ADR 0052; no AppleWorks print
  shows one: both public files print an introduction layout).
- **Page clip**: each page is clipped to the printer's imageable area (`gS 0 0 552 728 rC`):
  objects left of it or above it print cut (`notsort.db`'s name column, 21 points left of
  it). A print record storing 0 dpi in one direction uses the other for this (ADR 0063).
  The emulator's LaserWriter 8 replaces records written by other drivers with its own
  defaults (Letter, imageable 30, 31 – 582, 761; `page-setup.md`), so `Dark Side`'s header
  and `Collection`'s title print cut at y 31 there; we keep the file's record (ADR 0068).
- **Header and footer**: the document's own header and footer (`DocInfo` zones) print at the
  top and bottom of the text area, at the stored margins, as tall as the frame's stored box
  or (generations 1–3, none stored) its text; the layout's parts print between them (ADR
  0068). `Dark Side`: a one-line Helvetica-Bold 12 header at y 20, baseline 29, the first
  record's baseline 41, 49 records a page; `Sales Report` and `Names and Addresses`: the
  footer's baseline 753 above the 36-point bottom margin.
- **Paint frames and pictures**: a paint frame (the introductions' tool icons) shows its
  bitmap at one pixel a point, cut at the frame (`bitmaps.md`); a picture that draws text
  with QuickDraw's text opcodes prints that text (`pictures.md`, `Family and Friends List`).

## Field fonts

In a generation 2–3 database whose cell table holds text values stored with their own
style runs (database values, flag word top nibble 2), AppleWorks 6 prints every field
value in Helvetica 12, whatever the field object or the runs store (`Medical CW2DBase`:
Bookman 10/12 stored; `Dark Side`; patched copies with other fonts or 18 points print the
same). The face is carried: a value prints in the face of the field drawn before it (the
previous non-empty value, across records and pages); a styled value prints plain and passes
plain on (8,985 of `Medical`'s 9,047 printed values). Databases without styled values print
the field object's own font and face (`Ladies.db`, patched copies too). Evidence and the
rules tried: ADR 0063.

In generations 4–6 a styled value stores its runs after its text: a pad byte to an even
length, a run count, then the runs as in a text zone (12 bytes in generation 5:
`char_run.rs`); the value's size word covers them exactly (`Database::value_runs`). Such a
value prints in its first run's font and size, in the field object's face and colour (ADR
0068): `Making a Presentation`'s 24-point fields print a 30-point run at 30 (page 5) and
16-point runs at 16 (page 6, where the second run says plain and AppleWorks still prints
Times-Bold).

## Record pictures (`DataPict`, v5–6)

Pictures pasted into multimedia fields live in a zone right after the document header
(libmwaw `ClarisWksGraph::readDatabasePictZone`; `picture/record_pictures.rs`). Its 32-bit
end offset is followed, at the next 512-byte boundary *B*, by two 16-byte list headers
(`0000000c 0000ffff 00000008 00000001`), a list header with the entry count *N* (+36), and *N*
28-byte entries: data size, eight words, first and last block (u32, 512-byte blocks counted
from *B*). An entry's data, at *B* + 512 · first block, is a 32-bit length and a PICT (or a
`QTIM` record) and a 32-bit zero. Public corpus: `Product Brochure` (5 entries) and `Photo
Album` (2); four of the seven are version-1 PICTs whose stored length runs past their own size
word (padding), which the file-wide picture scan does not accept, so the entries are read
here and added to `Document::pictures` (`Database::record_pictures`).

A multimedia field's value is the picture id, counted from 1: `Product Brochure`'s records
valued 1, 2, 3 and 4 are the binoculars, the Oregon-coast photo, the hiking boots and the
sunglasses, which are entries 0–3 (entry 4, a tent, is not used by any record);
`Database::record_picture`. libmwaw looks the value up as a 0-based entry index
([upstream-issues.md](../learnings/upstream-issues.md), L16). The id is not text: plain text,
Markdown and CSV leave the field empty, as libmwaw does.

Markdown and CSV (`cwk table`, `cwk md`, the differential) keep the table of all records;
PDF, HTML, SVG and PNG print the layout.
