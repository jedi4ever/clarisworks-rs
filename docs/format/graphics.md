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
| 20 | 2 | line width, 8.8 fixed point (a hairline stores 4/256 point) | libmwaw reads the high byte only; public `Job Application`: lines storing `00 04` print with `.016 lw` |
| 22 | 1 | line colour index | libmwaw |
| 23 | 1 | fill colour index | libmwaw |
| 25 / 27 | 1 / 1 | line / fill pattern (1 none, 2 solid; gen 1: 24 / 25) | libmwaw |
| 28 | 2 | ordering (gen 1: 26) | libmwaw |
| 30 | … | type-specific (gen 1: 28) | libmwaw `readShape` |
| 39 | 1 | text wrap gutter in points (ClarisWorks 5 and AppleWorks 6; byte 38 is a flag byte) | AppleScript `wrap gutter` (`pGtr`) set to 5 and 12 changed only this byte (`tools/emulator/guest/wrap-documents.applescript`); public ClarisWorks 5 files: 5 in 292 of 295 regular-wrap objects, 0 in 2 (ADR 0061) |

Type-specific bytes: zone frame: +2 zone id, +6 link index (linked text frames count up);
round rectangle: corner diameters (width, then height after one word), radius = half,
capped at half the box; arc: start angle and sweep in degrees, clockwise from 12 o'clock;
shapes of generations 4–5 end with a rotation word (gen 6: 6 bytes before the end).

Text wrap (byte 1 bits 0–1) as AppleWorks 6 prints it: regular wrap keeps text out of the
bounds grown by the pen, and sideways by the gutter (ADR 0061). Irregular wrap keeps text out
of an oval's, rounded rectangle's, arc's (pie wedge) or polygon's outline grown by half the
pen, or out of a line's printed stroke, then grown by the gutter all round. Rectangles,
pictures (whatever they show), frames and rotated objects (the unrotated shape counts) keep
the regular box (ADR 0064, synthetic prints). Corpus: 4 irregular records in 2 public files,
none in the private set; 5 public records store 3 (both bits).

Which text wraps (ADR 0067, ADR 0069, AppleWorks 6 prints): a word-processing body always; a
text frame (lone or a linked chain) round wrap objects drawn after it only when its text zone
is linkable (text-type byte bit 0x04, [text-frames.md](text-frames.md)), in every kind of
document: public `Annual Report`, `Newsletter 1` and `Newsletter 3` wrap their linkable chains
and lone frames, `Newsletter 4` and `Newsletter 5` (no chains) their linkable lone frames
round rectangles a script added; plain frames run under the object, beside chains too
(`Annual Report` zone 6, `Newsletter 1` zone 15, `Newsletter 5` zone 11), in `Holiday Letter`,
`Business Plan`, `Direct Mail`, every drawing AppleWorks 6 made, the spreadsheet `Purchase
Order`, and plain word-processing text boxes (`wb_*`). A line's printed stroke reaches half its pen left of and above it, half the pen plus
1 point right of and below it from pen 2 on (QuickDraw's pen hangs right and below); a line
with regular wrap keeps half its pen sideways and the whole pen above and below. A turned
object of a file saved before AppleWorks 6 wraps by its turned box grown by pen and gutter
all round (`Newsletter 1`). Record byte 3 differs between frames AppleWorks 6 made (0x93,
0x97, 0x17: bit 4 set) and public ones (0x03, 0x07), but flipping a bit of it makes AppleWorks
6 refuse to open the file (error -1700), so it is no plain flag; meaning unknown (wrap is the
text zone's linkable bit, ADR 0069).

A linked chain's overflow: AppleWorks draws the text its last frame cannot hold on below that
frame, under the frame's clip (`gS x y w h rC`), so none of it prints, not even past the page
(public `Newsletter 1`: its third column's overflow is drawn down to y 1076 inside a clip
ending at 528; ADR 0069). The renderer drops it (ADR 0041).

Verified with `tools/research/graphics_check.py` against libmwaw's debug dumps: all 10 821
records libmwaw decodes are found at the same offsets with the same type, zone id and
box (corpus: 349 files).

## Colours and patterns

Colour bytes index a 256-colour palette from generation 2 on: 16 fixed colours, the
6×6×6 web cube in descending order without white, black and the fixed colours, then red,
green, blue and grey ramps (libmwaw `ClarisWksStyleManager` default list; reconstructed,
256 entries equal). The palette is the shared one of `style/colors.rs` (`palette_color`,
also used for character colours; generation 1 has its own 81 colours there, see
`styles.md`). Patterns are the 64 standard 8×8 patterns (`graphics/pattern.rs`,
`pattern_rows`: libmwaw's default list; files may append their own as ids 65+ in a
`PatternList`, not read). A set bit paints the object's colour, a clear bit white (libmwaw
`readGroupDef` sets the pattern's second colour to the line or surface colour); the coverage
(set pixels / 64) blends the colour on white (`Rgb::on_white`) for a mean colour. The PDF and
HTML renderer tile two-colour patterns (ids 3–64 that are neither empty nor solid) as 8×8
point tiles for fills and lines (ADR 0030), the first tile at the shape's corner less half its
pen, over the pattern's background colour: AppleWorks prints a patterned area as an image of
that box whose first pixel is the pattern's first (synthetic `ds_pat_phase`, ADR 0077). Public corpus: 121 patterned
fills in 51 files, 53 patterned lines in 22; private set: 36 fills in 14 files. The private
visual score is the same with the tiles as with the mean colour (1,210 of 1,364).

Fill kind 1 makes the fill-pattern byte a 1-based wallpaper id: 20 built-in colour textures
(libmwaw `setDefaultWallPaperList`; no file stores them). We keep only the representative
colour libmwaw gives each (`wallpaper_colour`), not the textures (the application's
artwork). No public or private file uses a wallpaper.

### Rotation

Shapes (line, rectangle, round rectangle, oval, arc, polygon) of generations 4–6 store a
rotation word: the last word of the record (generation 6: six bytes before its end; libmwaw
`readShape`). The stored bounds are the unrotated shape; libmwaw turns it by the negated
angle about the centre of those bounds, so the stored angle is counter-clockwise on the page.
The renderer turns the whole shape (and its arrow heads) so (`ShapeItem.rotation`). No public
or private file has a rotated shape. Frames and pictures store the same word (libmwaw ignores
it): 30 text frames in 13 public drawings, 7 in a database and a spreadsheet, 2 pictures;
`For Your Information` (270) prints its title upright along the left edge, `Newsletter 1`
turns two pull quotes by 16. Text boxes turn with their frame (`TextBlock.rotation`) and
pictures with theirs (`ImageItem.rotation`), in the PDF, HTML and SVG writers.

A picture whose record byte 1 holds 2 in its fill bits (0x08; `FillKind::Unknown(2)`,
`GraphicObject::is_mirrored`) is drawn mirrored left to right inside its box, before its turn.
**Corpus:** the two public pictures that store it: AppleWorks 6 printed `Garage Sale Sign`'s
left arrow as the same picture as its right arrow, mirrored, and `One-Fold BW`'s glasses
(also turned 180) upside down, not turned round (`ImageItem.mirrored`).

### Gradients

An object whose zone-type byte has bit 0x10 fills with a gradient; its fill-pattern byte is
the gradient id (libmwaw `ClarisWksGraph::readGroupDef`, `updateGradient`; public corpus:
12 files, ids 0–33). Ids 0–31 are built-in gradients that files never store
(`style/gradient_defaults.rs`, from libmwaw's default list: shape, colour count, angle,
focus, centre box, colours; unset colours are black, the second white). Ids 32 and up are
the document's own, in a record list of the `STYL` zone recognised by its shape (40-byte
records, 64-byte header holding the ids 0–31; libmwaw `readGradientList`, `readGenStyle`):

| Offset | Size | Field |
|---|---|---|
| 0 | 24 | four colours, each three 16-bit channels |
| 24 | 1 | colour count, 2–4 |
| 25 | 1 | shape: 0 linear, 1 radial, 2 rectangular |
| 26 | 2 | angle in degrees (linear) |
| 28 | 4 | focus, 16.16 fixed point |
| 32 | 8 | centre box in percent: top, left, bottom, right |

Direction and colour order were set against the application's own previews on the private
set (0977: linear, angle 90, black at the bottom, the last colour at the top; 0064 and
1002: rectangular, centre box at the top-right corner with the last colour there): a linear
gradient runs from the first colour at the edge the angle points away from (angle counted
counter-clockwise from left-to-right) to the last; radial and rectangular ones have the
last colour in the centre box and the first at the far edge. The renderer spreads linear
colours over the `focus` share of the axis (a focus near 0 mirrors them around the middle,
libmwaw's "axial"; not seen in the private set) and draws rectangular gradients as radial
ones (PDF and SVG have no rectangular shading). `Document::gradient(id)` resolves an id.

### Arrow heads

Zone-type bits 0x40 and 0x80 put an arrow head at a line's start and end
(`GraphicStyle::arrows`; libmwaw `readGroupDef` uses a generic plain arrow). The file
stores no head size: the renderer draws a filled triangle 5 + 3 × pen width points long
and about half as wide, in the line colour (private set: 11 to 60 arrows per chart).

### Frames

A frame object (text box, spreadsheet, painting) has the same style fields as a shape: its
fill and border are drawn behind what it shows (`build/frame_items.rs`, `frame_backdrop`) in
drawings, and for free-standing text boxes in word processing too (synthetic `ds_box_wp`: a
yellow, blue-bordered box prints both; ADR 0077).
Public `Job Application`: the blue bars are text frames with a solid blue fill (AppleWorks
prints them as a fill under the white text); `Business Plan`: label frames with a white
fill and a border that cover a bar behind them.

A spreadsheet frame (a `Zone` object showing a spreadsheet zone other than a spreadsheet
document's own zone 1) prints the cells it shows (`build/sheet_frame.rs`, ADR 0045): from A1,
in the sheet's stored column widths and row heights, the columns and rows that start inside
the frame, the last of each cut at the frame's edge; cell fills, fonts, number formats,
borders, alignment and (when the sheet shows it) the grid as in a printed sheet (ADR 0042,
text on the row's bottom); headings when the sheet's display flags show them. AppleWorks
paints the frame's fill before the cells in every kind of document (public `Memo 1`, a word
processing letter: a white frame over its black shadow rectangle) and strokes its border
after them (`Car For Sale Sign`: `2 lw … rS` after the cells). When several frames show one
sheet, each continues below the rows the frame before it (in drawing order) holds whole:
public `Olympic Project`'s medal table is two frames of zone 15, the second starting at row
29, the first row that does not fit the first frame. The frame records differ only in their
bounds and the word at +4 of the type-specific part (0 for the first, 1 for the second; also
1 in the zone-1 frames of spreadsheet documents and in painting frames), so no scroll
position is stored there. Public corpus: 11 frames in 6 drawings, 9 in 8 word-processing
documents, 3 empty ones in a spreadsheet.

A chart object (type 9) prints its own rectangle, its plot, title and legend (`charts.md`).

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
of a page (libmwaw `DSET::updateChildPositions`). A bottom edge exactly on a break belongs to
the page above (libmwaw moves it down a page): **corpus:** in 46 private word-processing
files a short body frame (a section's last column region) ends exactly on a break, and
AppleWorks' stored page count has no page for it (ADR 0029). A zone's own page record overrides the
height when it lies between half and the whole paper height. In a drawing, the master-page
record (zone type 0xa, at the origin of zone 1) gives the page height when it lies between
half and all of the printable height; a smaller one is not the page height (corpus: one
master record is only 36 points high). Both rules change only how objects are paginated
(`layout/pages.rs`), never `Document.page`, so they stay in the layout code.

### Whole points (ADR 0077)

AppleWorks prints through QuickDraw, which draws on whole points: every edge, line end and
polygon vertex is truncated to the whole point at or before it (`floor`), and a group moves
its members by its own corner truncated the same way. The pen of width `p` is a square
covering `[x − ⌈p/2⌉, x − ⌈p/2⌉ + p]` round an outline point `x`: an odd pen's centre line
hangs half a point up and left of the edge, an even pen is centred, a hairline (`00 04`)
draws one point inside (its centre half a point down and right). A line covers the hull its
square pen sweeps from end to end; a rounded rectangle's border runs at the corner radius
less half the pen. Evidence: synthetic `ds_frac_*` (objects at 100, 100.25, 100.5, 100.75
print identically: `99.5 119.5 100 50 rS` for a pen-1 frame of `[100, 120, 200, 170]`) and
`ds_lines` (`203 98 159.5 @c` for pen 3 from 100 to 300 at 160; `347 183 -6 6 453 207 6 347
177 @a` for pen 6 from (350, 180) to (450, 210)). We apply it to shapes, pictures and painting
frames in every kind but databases (`build/print_grid.rs`, `build/print_pen.rs`); frame text
keeps its stored bounds.

### Drawing pages

A drawing document prints its `DocInfo` page grid (pages across × down), row by row; each
page is a cell of the canvas as wide as the text area and as high as the page height above.
Every cell prints, empty ones too, and an object goes to the cell holding its centre
(`layout/drawing_grid.rs`, ADR 0041; the bottom-edge rule above stays for the other kinds).
**Corpus:** AppleWorks 6 printed exactly the grid for all 95 public drawings (slide templates
1 × 4 whose later pages show only the master page; `Newsletter 3`, 2 × 1, whose second page's
objects start at x = 468, the text width). The header and footer print in their frames on the
master page (zone-type 4), inside the text area (`Function Lesson`: footer line at 711 pt).
Each page is cut to its cell (AppleWorks clips every page to the text area: `gS 22 24 540 720
rC` in `Job Application`'s print), and an object reaching more than half a point into a
neighbouring cell prints there too, moved by the cell's offset and cut at the edge
(`build/page_edges.rs`, `RenderPage::clip`, ADR 0045). Text blocks are not copied (their box
is the room they were laid out in). Public corpus: 15 drawings have an object more than a
point past its cell (crop marks of business cards, a background bar past the page's foot in
`Flyer 2`, frames past the edge in `Memo 4` and `Newsletter 4`).

The master page (the zone a zone-1 object of zone type `0xa` shows, `layout/roles.rs`) prints
once on every page at the page's origin; the grid pass skips its placeholder object, which
had placed the master a second time on the page holding the placeholder's centre (ADR 0077).
