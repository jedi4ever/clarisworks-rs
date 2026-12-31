# AppleWorks 6 tables

Tables made with Table > Insert Table… in an AppleWorks 6 document (not spreadsheet frames:
those are in [tables.md](tables.md)). No public or private file has one, so the facts below
come from synthetic documents made in AppleWorks 6 itself in the emulator
(`tools/emulator/guest/make-tables.applescript` with `make_tables.py`, one thing varied per
document; fixtures `crates/clarisworks/tests/fixtures/aw6-tables/`), read with libmwaw's field
positions (`ClarisWksTable::readTableZone`, `readTableBorders`, `readTableCells`). Parser:
`aw6_table.rs` (`Document::aw6_tables`); renderer: `build/aw6_table_items.rs`. Decision:
[ADR 0052](../adrs/0052-character-styles-and-record-pictures.md).

## Where a table sits

The body text holds a `Graphic` token for a graphics zone whose one object is a zone object
of kind `Table` (kind byte 6) with the table's box (466 × 51 points for the 2 × 3 sample, as
wide as the text column). The table is laid out inline, like other inline graphics. Each
typed-in cell has its own text zone (frame position `Table`), placed in a graphics zone as a
text box 2 points inside the cell (2, 2 to 153.3, 26 in a 155.3 × 29 cell).

## The table zone

A `DSET` of kind 6: +22 the zone id, +24 and +28 the width and height (32-bit, 8 fraction
bits, as every coordinate below). Right after the `DSET` (its size word + 8) come record lists
([styles.md](styles.md), Record lists):

1. **Borders**, 18-byte records: start point y, x; end point y, x; style lookup id (u16).
   A 2 × 3 table has 17 segments: each cell edge once (3 · 3 horizontal + 2 · 4 vertical).
2. **Cells**, 32-byte records: top, left, bottom, right; a size (height, width) libmwaw calls
   `bdSize`; the cell's text zone id (u32, 0 when nothing was ever typed); a word; the style
   lookup id (u16). Stored row by row: 6 cells for 2 × 3, 6 for 3 × 2, 1 for 1 × 1, 25 for
   5 × 5; the cell boxes tile the table.
3. Two integer lists (empty in every sample), a pointer list (16 bytes per cell, memory
   addresses) and one border-id list per cell side; not read.

A style lookup id resolves through the style sheet: its graphic style gives the border's line
(width, colour) and the cell's fill; its `KSEN` record the line kind, the cell's vertical
alignment and diagonals ([character-styles.md](character-styles.md)). In the samples every
border and cell style is plain (1-point black lines, no fill).

## Where the cell text lives

The cells' text boxes are the objects of one graphics zone of their own (zone 4 for the first
table of the LibreOffice `writer__ClarisWorks_6.0.cwk`, 14 text boxes 2 points inside their
cells), which no object or token links: the zone graph takes it for a root, as libmwaw does.
Placed as a page object it drew every table's cell text again at the text area's top-left
corner, so the second table's cells printed over the first table (ADR 0074). Page placement
leaves such zones out (`layout/table_cells.rs`: a graphics zone whose objects are all text
boxes of table cells); the text is drawn only inside the cells.

## Reading order

AppleWorks 6's print of the public LibreOffice `writer__ClarisWorks_6.0.cwk` (emulator, ADR
0075) lays each table out row by row in its cell list's order; it draws the cells' text boxes
last-typed first (the reverse of their order in the cells' graphics zone, which follows the
typing: `yellow`, typed last into row 2, has the highest zone id) and the page's own text box
after the body. Plain text reads a table where it sits in the body, one cell per line in the
cell list's order, the order libmwaw sends them (`layout/table_order.rs`); the cells'
graphics zone, which no object links, is no page root. Page text boxes keep their place
before the body, as for every document.

## How we draw it

At the inline object's place: cell fills, then the border segments in their style's line
colour and width (1-point black when the style does not resolve), then each cell's text laid
out in the cell box inset by 2 points. Not yet: `KSEN` line kinds (dashed, double), vertical
alignment and diagonals (no sample has them), rows that grow with their text.
