# Graphics zones and frame placement

The drawing layer of every document: graphics zones (`DSET` kind 0, libmwaw "GroupDef")
hold shapes, pictures and *frames* that show other zones (text boxes, nested groups,
spreadsheets, paintings). Their positions place text boxes, headers and footers on pages.
Parser: `crates/clarisworks/src/graphics/`, placement: `crates/clarisworks/src/layout/`.
Decisions: [ADR 0014](../adrs/0014-graphics-zones-and-reading-order.md).

## Zone start (all non-text `DSET` zones)

| Offset from tag | Size | Field | Source |
|---|---|---|---|
| 0 | 4 | `DSET` | libmwaw `ClarisWksDocument::readDSET` |
| 4 | 4 | size of the rest | libmwaw |
| 8 | 2 | record count N | libmwaw |
| 14 | 2 | record size | libmwaw; corpus: 38 (gen 1), 40 (gen 2), 46 (gen 4–5), 50 (gen 6) |
| 16 | 2 | header size | libmwaw; corpus: always 72 for graphics zones |
| 20 | 1 | zone kind: 0 graphics, 1 text, 2 spreadsheet, 3 database, 4 painting, 5 presentation, 6 table | libmwaw |
| 22 | 2 | zone id | libmwaw |

size = 12 + header size + N × record size, exactly (corpus: holds for every graphics zone
libmwaw reads; a zone that does not add up is skipped). The records are the last N × size
bytes of the zone. The 42 bytes before them hold the page record; its 32-bit values at +8
and +12 are the zone's page width and height (libmwaw `readGroupUnknown`, "dim").

## Object record

Generation 1 drops the high pattern bytes, so its fields after byte 23 shift by two.

| Offset | Size | Field | Source |
|---|---|---|---|
| 0 | 1 | type: 1 zone, 2 line, 3 rectangle, 4 round rectangle, 5 oval, 6 arc, 7 polygon, 8 picture, 9 chart, 10 database field, 11 old text box, 14 movie, 18 QuickTime (gen 1: 1 zone, 4 line, 5 rect, 6 round rect, 7 oval, 8 arc, 9 polygon, 11 picture, 12 chart, 13 field) | libmwaw `readGroupDef` |
| 1 | 1 | bits 0–1 text wrap (none, regular, irregular); bits 2.. fill kind (1 = wallpaper) | libmwaw |
| 2 | 1 | zone type: bit 0 line direction / closed polygon, bit 4 gradient fill, bit 6/7 arrows; low nibble 4 = header/footer, 0xa = master page | libmwaw |
| 4 | 16 | two corners, y then x, 32-bit fixed point (value / 256 points); either order | libmwaw; corpus |
| 20 | 1 | line width (points, signed) | libmwaw |
| 22 | 1 | line colour index | libmwaw |
| 23 | 1 | fill colour index | libmwaw |
| 25 / 27 | 1 / 1 | line / fill pattern (1 none, 2 solid; gen 1: 24 / 25) | libmwaw |
| 28 | 2 | ordering (gen 1: 26) | libmwaw |
| 30 | … | type-specific (gen 1: 28) | libmwaw `readShape` |

Type-specific bytes: zone frame: +2 zone id, +6 link index (linked text frames count up);
round rectangle: corner diameters (width, then height after one word), radius = half,
capped at half the box; arc: start angle and sweep in degrees, clockwise from 12 o'clock;
shapes of generations 4–5 end with a rotation word (gen 6: 6 bytes before the end).

Verified with `tools/research/graphics_check.py` against libmwaw's debug dumps: all 10 821
records libmwaw decodes are found at the same offsets with the same type, zone id and
box (corpus: 349 files).

## Colours and patterns

Colour bytes index a 256-colour palette from generation 2 on: 16 fixed colours, the
6×6×6 web cube in descending order without white, black and the fixed colours, then red,
green, blue and grey ramps (libmwaw `ClarisWksStyleManager` default list; reconstructed,
256 entries equal). The palette is the shared one of `style/colors.rs` (`palette_color`,
also used for character colours; generation 1 has its own 81 colours there, see
`styles.md`). Patterns are the 64 standard 8×8 patterns (`graphics/pattern.rs`); we keep
their coverage (set pixels / 64) to blend the colour on white (`Rgb::on_white`).

## Data after the zone

In object order, after a group header struct and its 16-bit int lists: one block per
polygon (struct: count, …, point size, header size; points y, x fixed point relative to the
object's top-left; with 26-byte points two control points and a flag word whose top two
bits ≥ 2 mark a smooth vertex), two per picture (the PICT data, then an extra block), two
per chart (one in gen 1), one per old text box (zone id at +14). Generation 6 adds an empty
block after every object. Source: libmwaw `readGroupData`, `readPolygonData`; corpus:
1 058 of 1 058 polygon blocks, 119 of 119 pictures linked to a found PICT.

## Text zones as frames

Text zones carry tokens (decoded once, as `TextFrame.tokens`; layout and field names in
`text-tokens.md`) and, after the text chunks (after the field names when there are field
tokens), a section struct (records of 0x4e bytes from gen 4: first page at +4, column
count at +12, column widths in points at +14 (u16 each), the space before each column at
+32 (i16 each, 0 for the first), start at +52 (bits 0–1 non-zero: on a new page, else on a
new line), title page at +56, continuous header/footer at +58 bit 0x100, four header and
footer zone ids at +62), read into `TextFrame.sections`. A section's position is the
character after its section break (0x0c). Source: libmwaw `readTokens`, `readTextSection`
(it reads up to 10 widths; more than 9 would reach the gaps at +32, so
`TextSection::column_layout` takes 1–9 columns of non-zero width). Corpus: `Newsletter 2`
sections hold 228 + 12 + 228 = 468 points, the page width less its margins; `Telecom Quick
Reference` 343 + 10 + 344 in a 698-point landscape content area.

## Coordinates and pages

Objects of a zone lie on one tall strip of pages. Nested group members are stored relative
to the group's top-left corner (corpus: 788 groups fit only that reading, none only the
absolute one). A page is the printable height of `Document.page` (paper minus top and
bottom margins of the `DocHeader`, `page-setup.md`; US Letter with 36-point margins when it
does not validate). An object belongs to
the page of its bottom edge, pulled up a page when it straddles a break by more than a tenth
of a page (libmwaw `DSET::updateChildPositions`). A zone's own page record overrides the
height when it lies between half and the whole paper height. In a drawing, the master-page
record (zone type 0xa, at the origin of zone 1) gives the page height when it lies between
half and all of the printable height; a smaller one is not the page height (corpus: one
master record is only 36 points high). Both rules change only how objects are paginated
(`layout/pages.rs`), never `Document.page`, so they stay in the layout code.
