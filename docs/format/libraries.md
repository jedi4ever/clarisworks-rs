# ClarisWorks 5 clip-art libraries (`CWLi`)

ClarisWorks 4 and 5 keep clip art in **libraries** (File > Library: a floating palette that
shows one entry at a time with its name); ClarisWorks 5.0 ships 54 of them
(`ClarisWorks Libraries/`: animals, flags, maps, arrows, slide layouts, web graphics…).
AppleWorks 6 replaced them with **Clippings**: folders of ordinary picture files (the
installed `AppleWorks 6:Clippings:Animals:cat` is an EPS file of type `PEPS`, the photos are
JPEG), so AppleWorks 6 writes no library file and there is nothing else to decode. No other
reader opens `CWLi` files, libmwaw included (0 of 54).

Evidence:

- **public**: the 54 libraries of the Infinite Mac `ClarisWorks.zip` (ClarisWorks 5.0's own,
  1,173 entries; `make corpus` keeps them in `corpus/libraries/infinite-mac/`, never
  committed). Every fact below holds in all 54; corpus test `library_corpus_test.rs` pins
  the entry count of each file.
- **content check**: the slide-layout libraries' entries hold text boxes whose words name
  the entry (the 7 "Field Trip" entries: *Title* shows "Field Trip / Your Name / Your
  Class", *Outline* an outline, *Trip Details* the heading "Trip Details"), which ties the
  n-th name to the n-th object; the clip-art ones draw what their names say (the contact
  sheets of *Animals*, *Flags*, *Tools* were looked at).
- **emulator**: five libraries made by ClarisWorks 5.0 itself (Infinite Mac's copy of the
  application, run in the emulator by `tools/emulator/make_libraries.py`), one change apart:
  a rectangle; plus an oval; the oval renamed "Ball"; plus a text box; plus a group of all
  three. Committed as `tests/fixtures/libraries/cw5-*` (ours), pinned by
  `library_emulator_test.rs`. Each Add appended a 34-byte name record ("Object N") and a
  zone-1 object; the rename changed only the name record, the shown name at 80 and byte 336.
- **builder**: `crates/clarisworks/tests/support/library.rs` writes the layout below; the
  committed `tests/fixtures/libraries/builder-shapes` is made by it.

Parser: `library/` (`Document::library`), `layout/library_sheet.rs` (pages), style lists
through `style/style_zone.rs`. Decision: [ADR 0073](../adrs/0073-clip-art-libraries.md).

## Layout

A library is a ClarisWorks 5 drawing without the document header, page setup and end table:

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 0 | 1 | generation: 5 | 54 of 54 |
| 1 | 2 | build (`02 81`, `07 75`, `07 b0` …), as in documents | 54 |
| 3 | 1 | 0 | 54 |
| 4 | 4 | **`CWLi`** where documents have `BOBO` | 54 |
| 8 | 4 | creator: `BOBO` (40 files) or `Bobo` (14) | 54 |
| 12 | 4 | creating version: `04 00 00 00` (29), `05 07 xx 00` (25); a new library repeats bytes 0–3 (`05 00 91 00` from ClarisWorks 5.0 v1) | 54 + emulator; not used |
| 16 | 8 | 0 | 54 |
| 24 | 4 | a memory address | not read |
| 32 | 24 | palette state: `0030 0040` or `0040 0040`, `000c 007f`…, a rectangle | not read |
| 80 | 256 | Pascal string: the name of the entry the palette showed when saved, the last added or renamed one (the buffer keeps older, longer names' bytes after it) | 54 + emulator: an entry name |
| 336 | 1 | 1 when the palette's name panel was open (emulator: 0 → 1 on opening it) | not read |
| 337 | 21 | palette state (`0002` in slide libraries, `0004` in clip art at 338) | not read |
| **358** (`0x166`) | | **the style lists**, then the name list, the handle list, the zones | 54 |

The kind byte a version 5 document has at 268 falls inside the name buffer (0 in all 54);
we treat a library as a drawing.

### The list chain

From byte 358, record lists (`styles.md`: 32-bit size, count, type −1, 0, record size,
header size, …) follow each other by their size words, exactly as the lists inside a
document's `STYL` zone, but with no `STYL` tag, no zone length and no end table pointing at
them:

1. the style lists: `STYL` (style definitions, 28-byte records), `HASH`, `CHAR`, `HASH`,
   `CELL`, `HASH`, `GRPH`, `HASH`, `RULR`, `HASH`, `LKUP`, `NAME`, four lists that are empty
   or untagged, then `FNTM` (font names, 68-byte records): 54 of 54, same order;
2. **the entry names**: the list right after `FNTM`, no header, record size 34, one record
   per entry in palette order;
3. a list of 4-byte records (memory handles, one per zone id 0 … n), not read;
4. the zones (`DSET`), as in a drawing;
5. at the end a `MRKS` block with an empty `MOBJ` list instead of the end table.

| Name record byte | Field | Evidence |
|---|---|---|
| 0 | 1 | 1,173 of 1,173 entries |
| 1 | name length (≤ 32; longest seen 27) | all |
| 2 … | the name (Mac Roman); bytes after it are left over from older names | all |

### Entries

Zone 1 is a graphics zone with **one object per entry**, in palette order; the n-th name
belongs to the n-th object (count equal in 54 of 54). The object is what the palette puts into a
document: a group (928 entries), a single shape (149: polygons, rectangles, ovals,
round rectangles, arcs, a line), a picture (26 PICT), a painting frame (69, bitmap zones:
the web-graphics and slide libraries) or another frame (1: a spreadsheet chart). No public
entry is a bare text box (text sits in groups). Bounds are stored where the entries were
when added (one under another on a tall canvas, e.g. top 69 … 4,300 points); they carry no
meaning for the library. A group's art may reach past the group's bounds (4 of the 5
"Food Groups" entries).

## Model and output

`Document::library` (`Library`: creator, creating version, shown name, entries) is set for
`CWLi` files; `probe_kind` says `FileKind::Library`; the header's kind is `Drawing`.
`LibraryEntry`: name (raw bytes), kind (`LibraryEntryKind`), stored bounds, the zone-1
object; `Document::library_entry_objects(i)` gives the entry's objects placed from its
top-left corner, `Document::library_entry(i)` a copy holding only entry *i*.

AppleWorks prints nothing for a library (File > Print prints the front document; the
library is a palette), so the renderers draw a **contact sheet** (ADR 0073): entries at
their own size in palette order, left to right in rows on US Letter pages with half-inch
margins, 18 points apart, each over its name (9-point grey sans-serif); a cell is at least
72 points wide and as large as everything the entry draws; an entry larger than the
printable area gets a page of its own sized to it. The 54 public libraries make 160 pages.
Plain text: each entry's name, then the text of its text boxes. Markdown: a gallery (a
heading per entry, its SVG, its text). `cwk images`: one SVG per entry cut to its art,
besides the pictures and paintings as usual.

## Not decoded

The palette state fields; the handle list; ClarisWorks 4 libraries (none seen: all 54 are
generation 5, 29 of them first made by ClarisWorks 4 per bytes 12–15; the emulator has
ClarisWorks 5.0 only).

Entries made from a painting and a picture in the emulator (`make_library_art.py`, ADR 0075;
fixtures `cw5-paint`, `cw5-paint-picture`, `library_art_test.rs`): a paint frame with a pencil
line is a zone-1 object linking a bitmap zone (128 × 83 pixels for a 126 × 81 point frame,
the line's pixels where they were drawn); a pasted picture is a picture object whose data is a
32-bit length and the picture byte for byte, here our version 1 PICT with the pad byte it was
given. That padded picture is not decoded (a version 1 picture must end on its `ff` end
opcode, `pictures.md`), so its entry draws an empty frame. A `CWLi` file with
another generation byte is refused (`ParseError::NotClarisWorks`).
