# Text tokens (block 3 after a text zone)

Tokens tie something that is not plain text to a character position: a footnote, an inline
graphic, a page-number field, a mail-merge field. Parser: `token/mod.rs`,
`token/field_names.rs`; rendering: `layout/text_pieces.rs` and `plain_text.rs`. Sources: libmwaw `ClarisWksText::readTokens`
(layout), `ClarisWksText::sendText` (rendering); corpus counts from `cwk json` over the 349
files.

## Token entries

The block length is a multiple of the entry size: **32 bytes** up to ClarisWorks 5, **36** in
AppleWorks 6 (libmwaw; the corpus has no AW6 file with tokens, so the 36 is unverified).
A block of any other length is skipped: the frame keeps its text with no tokens.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | character position in the frame's text |
| 4 | 2 | type: 0 footnote, 1 graphic, 2 page number, 3 field |
| 6 | 2 | page-number variant (type 2): 0 page, 1 section, 2 page in section, 3 page count |
| 8 | 2 | zone id (types 0 and 1) |
| 10 | 22 / 26 | not decoded (libmwaw reads a box and some flags for graphics) |

Corpus: 591 tokens, all in v1–v5 files. The byte at the position is always the token's control
byte (libmwaw draws them from the token, not the byte):

| Type | Control byte | Tokens | Files |
|---|---|---|---|
| footnote | 0x02 | 7 | 3 |
| graphic | 0x03 | 495 | 83 |
| page number (variant 0) | 0x06 | 50 | 48 |
| page count (variant 3) | 0x06 | 32 | 31 |
| field | 0x06 | 7 | 1 |

## Field names

After the token block come one block per field token, in token order: a 32-bit length then a
Pascal string (length byte = block length − 1). The chunk descriptors start after them. If a
name block does not validate the whole token block is dropped (the descriptors could then not
be found either, so the frame is skipped). libmwaw `readTokens`; corpus: `Parent Letter`
(7 fields, e.g. `student name`).

## Footnotes

A footnote token's zone id is a text zone whose text type is 6 (`FramePosition::Footnote`).
Its text starts with 0x07 (footnote index), which prints nothing. libmwaw's text output writes
`[n]` at the anchor (n counts footnotes in body order, from 1) and, after the end of the
paragraph that cites it, `[n] ` followed by the footnote text on its own line. Corpus:
`Resumé Cover Letter`, `Telecom Quick Reference`, `_About Stationery` match byte for byte
after whitespace normalisation.

## Inline graphics

A graphic token names a graphics-group zone (zone kind 0). Each group ends with N object
records (N at offset 8, record size at 14, header size at 16; zone size − 12 = header + N ×
record size, libmwaw `ClarisWksGraph::readGroupZone`). Record byte 0 is the object type
(v2–6: 1 zone, 2–7 shapes, 8 picture, 9 chart, 10 data box, 11 old text box, 14 movie,
18 QuickTime; v1: 1 zone, 4–9 shapes, 11 picture, 12 chart, 13 data box —
`ClarisWksGraph::readGroupDef`). A zone object stores the zone it shows at record offset 32
(30 in v1). Corpus: 2136 groups in 323 files validate.

What libmwaw prints for an inline graphic (`ClarisWksGraph::sendGroup`, `canSendAsGraphic`,
`sendGroupChild`):

- a group whose objects can all be drawn into one picture becomes that picture; text inside
  it is not in the text output;
- otherwise each run of two or more drawable neighbours becomes a picture, and each other
  zone object is sent on its own: a text zone prints its text in place, a nested group
  recurses;
- drawable: shapes, charts, data boxes, bitmaps, text zones without footnote or graphic
  tokens, groups whose objects are all drawable; not drawable: pictures, movies,
  spreadsheets, databases.

Corpus: `Flyer 3` ("Minnesota"), `TIFF (IBMpc to Mac).doc -cw` match; `Read Me` keeps its
heading text box out (group of one text box, drawn whole), as libmwaw does.

### Placement in the PDF and HTML pages

The token's zone is drawn where the token sits in the text, like one big character: its
size is the union of the zone's object bounds (stored relative to the zone, from 0,0), its
bottom on the line's baseline, and the line grows to its height. A picture is drawn at its
object's bounds, not the PICT frame: AppleWorks stores the scaled size there (private set:
a 788 x 549 chart placed at 481 x 335, the page width). **private set:** 1,662 graphic
tokens in 274 files; before, the pictures flowed after the body, which put charts on page 2
and rows of side-by-side photos one per line. Pictures, shapes and nested groups are drawn;
text boxes inside an inline group and QuickTime objects are not yet
(`clarisworks-render/src/build/inline_objects.rs`, `inline_object.rs`).

## Rendering summary

| Token | Plain text |
|---|---|
| footnote | `[n]`, then `[n] text` after the paragraph |
| graphic | text of the text boxes libmwaw sends on their own (above), else nothing |
| page number / page count / section | nothing (libmwaw's text output prints page fields as nothing; for section number and page in section `ClarisWksText::sendText` inserts its own counters as text, which we do not copy) |
| field | `«name»` (libmwaw `sendText`, `TKN_FIELD`) |
| unknown type | nothing |

PDF and HTML (ADR 0027): footnote marks `[n]`, with the note at the bottom of the mark's page;
page number and page count of the page the token lands on (text that flows is laid out with a
placeholder as wide as the stored page count's digits and filled after pagination); the section
number (sections starting at or before the token); the page in the section, counted from the
section's stored first page (`TextSection.first_page`, 0-based, libmwaw
`ClarisWksText::readTextSection`). No "first page number" setting is known in the file. Markdown
keeps page fields empty.

## Date and time fields

The control bytes 0x04 (date) and 0x05 (time) in a frame's text are fields without a token:
the file stores no value; the date's format is the document's (Preferences > Text > Date
Format, `page-setup.md`, "Date format"). ClarisWorks shows the current date or
time. Source: libmwaw `ClarisWksText::sendText` (it sends a date field, and a time field with
`%H:%M`); corpus: date fields in 18 public and 98 private files, time fields in none (libmwaw
census).

- Plain text (`Document::plain_text`, `cwk text`): nothing, as libmwaw's text output.
- PDF and HTML: the moment of conversion passed in `RenderOptions::now` (ADR 0024): the date
  in the document's date format, `m/d/yy` (`7/3/26`) when it has none, the time as `HH:MM`;
  empty without one. `cwk pdf`, `cwk html` and
  `cwk serve` pass the local time, or `CWK_NOW` (`2026-07-03T09:05:00`) when set.
- What AppleWorks prints (ADR 0040, emulator prints, counts only): the moment of printing,
  never a saved date. Of 79 private documents with a date field, 56 printed the print date as
  `m/d/yy` (US system short date) and 18 as `Month d, yyyy`; public 31 and 5 of 47 (one more
  `Mon d, yyyy`). The long forms come from the document's date format byte (ADR 0062). No
  printed document has a time field.
