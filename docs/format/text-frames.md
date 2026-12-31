# Text frames (text `DSET` zones)

A text frame holds one run of text: the document body, a header, a footer, a footnote, a text
box or a table cell. Sources: libmwaw `ClarisWksDocument::readDSET` and
`ClarisWksText::readDSETZone`, `readFonts`, `readTextZoneSize`; OFV "DSET text frames".

## Zone header

Offsets from the `DSET` tag:

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | `DSET` |
| 4 | 4 | zone size *n*; the zone ends at 8 + *n* |
| 8 | 2 | number of child entries (stored at the end of the zone) |
| 10 | 4 | selection start |
| 14 | 4 | selection end |
| 18 | 1 | text type: high nibble = position (0 body if zone 1, 2 header, 4 footer, 6 footnote, 8 frame, e table); bit 0x04 = linkable frame (made with Options > Frame Links on: 0x86 / 0x8e against plain 0x82; every frame of a linked chain, some lone frames; AppleWorks wraps only these round the objects in front, ADR 0069) |
| 20 | 1 | zone kind: **1 = text** (0 graphics, 2 spreadsheet, 3 database, 4 bitmap, 5 presentation, 6 table) |
| 21 | 1 | 0 |
| 22 | 2 | zone id (1 = body) |
| 24 | 2 | unknown (always 0 in libmwaw's files) |
| 26 | 2 | father zone id |
| 28 | 4 | character count |
| 32 | 2 | chunk count |
| 34 | 2 | paragraph-run count |
| 36 | 2 | character-run count |

Child entries (one per column/page) sit in the last *N* × 24 / 28 / 30 bytes of the zone
(v1 / v2 / v4–6); see "Stored page columns" below.

## Stored page columns

The child entries are the layout AppleWorks saved: one record per column of each page (per
column region when a page holds several sections), in page order, decoded into
`TextFrame.stored_columns` for ClarisWorks 4–5 and AppleWorks 6 (30-byte records). Source:
libmwaw `ClarisWksText::readDSETZone` ("DSETT-i" entries: `posC`, box, `f0`, `y[real]`,
`order?`), meanings checked on the corpus.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | first character shown in the column |
| 4 | 2 | column box width (points) |
| 6 | 2 | column box height (points) |
| 8 | 4 | in-memory pointer (ignored) |
| 12 | 2 | number of text lines in the column |
| 14 | 2 | height those lines use (points) |
| 16 | 6 | unknown (libmwaw `f1`–`f3`; 0 in `alice`) |
| 22 | 2 | order: 0, 1, 2 … |
| 24 | 4 | id (v2 and later) |
| 28 | 2 | unknown |

**corpus:** in teacurran `alice` (62 pages, 12 pt lines) every record holds 54 lines and
648 points but the last, 44 lines and 528 points. For word-processing bodies with one section
and one column, the record count equals the stored page count in 144 of the 145 public files
that have records and 591 of 591 private ones. A column AppleWorks left empty (the unused
column of a section that ends early) has 0 lines and the same first character as the next
record. The parser keeps the records only when the first characters never decrease and none
passes the character count; else the list is empty.

## Blocks after the zone

Each block is a 32-bit length followed by that many bytes; a zero length is an empty block.

1. paragraph runs: 6 bytes each (v1) or 8 (later): start u32, ruler/style id i16, flags i16
   (decoded into `TextFrame.paragraphs`, see [styles.md](styles.md))
2. character runs (below)
3. tokens (footnotes, fields, page numbers, inline graphics; [text-tokens.md](text-tokens.md)),
   followed by one name block per field token
4. chunk descriptors: exactly 10 × chunk count bytes: logical offset u32, length u16, 4 unknown bytes
5. … one block per chunk with the text bytes

## Validation used by the parser

All must hold or the candidate is skipped (ADR 0005), except where noted:

- zone kind byte is 1 and the zone fits in the file, size ≥ 30
- every block length fits in the file
- character-run block length is a multiple of the entry size, run starts never decrease;
  **if not, the frame is kept with no runs** (libmwaw prints those texts; corpus: 23 zones in
  14 files, e.g. `_Invitation Index` has runs starting at 1 then 0)
- token block length is a multiple of the token entry size; if not, the frame is kept with no
  tokens
- descriptor block is exactly 10 × chunk count; logical offsets advance by the previous length
- each chunk's length equals its descriptor's
- joined chunks = character count + 1, and the last byte is NUL (removed). **corpus:** holds for
  every text frame libmwaw also reads.

## Character runs

| Generation | Entry size | Layout |
|---|---|---|
| 1, 2–3 | 10 | start u32, font u16, face u16, size u8, color index u8 |
| 4, 5 | 12 | as above, then a 16-bit style reference |
| 6 | 18 | as above, then a style reference (+10), a second face word (+12), four bytes not decoded |

The style reference is a style lookup id (`CharRun::style`, -1 read as none); what the run
shows is still its own font, face, size and colour ([character-styles.md](character-styles.md),
Character runs and their style).

Face bits (libmwaw `ClarisWksStyleManager::readFontAndPos`): 0x1 bold, 0x2 italic,
0x4 underline, 0x8 outline, 0x10 shadow, 0x20 condensed, 0x40 extended, 0x80 strike-through,
0x100/0x400 superscript, 0x200/0x800 subscript, 0x2000 double underline. libmwaw sends 0x100
as a baseline 20 % of the size up and 0x200 as 20 % down at full size, 0x400 / 0x800 as 33 %
up / down at 58 % of the size; a later bit wins. The PDF and HTML renderer draws them so,
rounded to whole points (ADR 0027).
The second face word of v6 runs (`CharRun.line_face`; libmwaw reads it for 14-byte and
longer runs) adds 0x1 underline, 0x2 double underline and 0x20 strike-through. Condensed and
extended letters are 1 point closer / further apart (libmwaw's letter spacing -1 / +1, the
QuickDraw condense / extend pixel); the renderer adds that after every character and counts
it when breaking lines (ADR 0030). Private set: 1,700 condensed runs in 255 files, 18
extended runs in 12; public: 23 / 56 runs in 3 / 8 files; no run uses outline, shadow or a
double underline in either set. Counting the spacing raised the private files whose page
count equals the stored one from 1,202 to 1,213 of 1,360 (11 better, none worse).
In v4–6 the font field indexes the document's font table; in v1–3 it is a Mac font number.
