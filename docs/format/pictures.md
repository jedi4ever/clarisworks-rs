# Pictures

ClarisWorks stores pictures as QuickDraw PICT data (Inside Macintosh: Imaging With QuickDraw,
"Picture Format"). `picture.rs` finds them; `cwk images` writes them out.

## Embedded pictures

A 32-bit length followed by that many bytes of PICT data, without the 512-byte header a PICT
*file* has. **corpus:** all 142 distinct PICT pictures libmwaw's debug build extracts (87 embedded,
55 previews) sit in the files exactly like this; we also find 21 more in spreadsheets and
databases that libmwaw does not extract (checked visually: logos, clip art, photos). libmwaw: `ClarisWksDocument::readZone` (unnamed zone whose first word
equals its size and which carries a PICT version marker).

PICT data:

| Offset | Size | Field |
|---|---|---|
| 0 | 2 | picture size (low 16 bits) |
| 2 | 8 | frame: top, left, bottom, right (signed 16-bit) |
| 10 | 2 | version 1: `11 01` |
| 10 | 6 | version 2: `00 11 02 ff` then the header opcode `0c 00` |
| … | | opcodes; the picture ends with `ff` (v1) or `00 ff` (v2) |

A picture object prints in its bounds truncated to whole points, as every drawn object
(`docs/format/graphics.md`, "Whole points"; synthetic `ds_frac_*`: a 64-point picture at 100,
100.25, 100.5 and 100.75 prints its image at `[64 0 0 66 100 200]` each time, ADR 0077).

## Saved preview

The `SNAP` entry (listed in the `ETBL` directory at the end of AppleWorks 6 files) holds a zero
byte, a 32-bit length and the PICT data. OFV "ETBL and saved SNAP preview"; corpus: all 55
previews. The parser marks a picture as the preview when it is preceded by a zero byte and an
entry length of picture length + 5.

## Validation (`picture.rs`)

- length fits in the file; frame has positive width and height
- version 2: the six-byte marker is required; the size word and end opcode are **not**:
  corpus pictures have stale size words (`0f84` for a 4002-byte picture; `0000` for 29 KB) and
  zero padding or trailing bytes after `00 ff`
- version 1 (weak two-byte marker): size word must equal the length and the data must end
  with `ff`
- offsets inside an accepted picture are not searched again

## Extended version 2 header: source rectangle

After the `0c00` header opcode, a version word `ff fe` marks the extended header (Inside
Macintosh: Imaging With QuickDraw, A-22): reserved word, horizontal and vertical resolution
(Fixed, bytes 20 and 24 of the PICT data), the **source rectangle** (bytes 28–35: top, left,
bottom, right) and a reserved long. The drawing opcodes use the source rectangle's
coordinates (the native resolution); the frame at bytes 2–9 is the same picture at 72 dpi.
**corpus (private set):** 1,140 of 1,613 version 2 pictures in 258 files have a source
rectangle bigger than the frame (990 of them at 200 dpi); scanned photos and maps.

`oxideav-pict 0.0.8` draws onto the frame without scaling, so those pictures showed their
top-left part, 1.5–3x enlarged (or nothing: `NoRaster` when no opcode touched the frame).
`picture_source.rs` (`at_source_resolution`) rewrites the frame to the source rectangle
before decoding (canvas capped at 16 Mpx); the renderer then scales the image into the
picture's frame. Upstream: [../learnings/upstream-issues.md](../learnings/upstream-issues.md).

## QuickTime images inside pictures

AppleWorks 6 stores pasted photos as a version 2 PICT whose only image is a
`CompressedQuickTime` opcode (`$8200`: length, matrix, matte, mode, source rect, mask, then a
QuickTime image description and the image data; Inside Macintosh: QuickTime, chapter 3). The
codec is named by the description's `cType`. Private test set: 178 such pictures in 52
documents, 125 `'tiff'` (a baseline TIFF: big-endian, uncompressed, one strip; 124 with 3 × 8-bit RGB,
1 with 8-bit palette indexes and a 768-value `ColorMap`, its image description carrying a
colour table: 2170 bytes instead of 86)
and 53 `'raw '`; none in the public corpus. `oxideav-pict` decodes `'raw '` itself and asks
the caller for other codecs; `clarisworks_render::pict::decode_pict` (used by `cwk images` and the
PDF renderer) adds an uncompressed-TIFF decoder (`pict/quicktime_tiff.rs`, TIFF 6.0 baseline
fields 256–279, 284, 320). Before it, those 125 pictures came out as solid black squares; after it,
347 of 349 decoded pictures in those documents have colour (the 2 left are a mostly-black and
a few-colour image, both also so before).

The parser exposes the image as `Picture::quicktime` (`QuickTimeImage`: codec, width, height,
depth, `payload` range in `Picture::data`; `Picture::quicktime_payload()`), found by walking the
picture's first opcodes (`picture/opcodes.rs`): `$001E`, a clip region `$0001`, then optionally
`$0032` (`EraseRect`) and `$001F` (`OpColor`) lead to `$8200` in every private picture; any
opcode outside a short known list ends the walk. Offsets inside the `$8200` data, after its
32-bit length (checked on all 178 private pictures): version at 0, matrix 2–37, matte size at
38, matte rect, mode, source rect, accuracy, mask region size at 64, then matte data, the mask
region (10 bytes in the 125 `'tiff'` pictures, none in the `'raw '` ones) and the image
description at 68 + matte + mask: size (86, or more with a colour table), `cType` at +4, width
+32, height +34, data size +44, depth +82; the image data follows the description. Matte data
never occurs in the private set, so its position is from Inside Macintosh only.
`$8201` (`UncompressedQuickTime`) does not occur in the private set or the corpus and is not
read. `'raw '` data is 24-bit RGB with rows of exactly width × 3 bytes (all 53).

## QuickTime picture objects (`QTIM` records)

AppleWorks 6 graphics objects of type 18 (QuickTime, libmwaw `ClarisWksGraph::readGroupDef`)
keep their image in the blocks after the graphics zone, where a picture would have its PICT,
but as a `QTIM` record (libmwaw `readQTimeData`, `readNamedPict`): an optional zero word, then

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | `QTIM` |
| 4 | 4 | two words, `0001 0001` in every private record |
| 8 | 4 | codec, four characters in `' '..'z'` |
| 12 | 4 | data length (not 0) |
| 16 | n | the image data |

Private test set: 48 records in 16 documents, 46 `'JPG '` (14 documents; a JFIF stream from
`SOI` to `EOI`, exactly the stored length) and 2 `'PDF '` (2 documents); none in the public
corpus. Private file 1347 holds 18 graphics zones of one QuickTime object each, every one
followed by a `QTIM 'JPG '` record and then the next `DSET`. The finder accepts a record where it
validates (`Picture::format == PictureFormat::QuickTimeRecord`, offset of the `QTIM` tag,
`data` the whole record, frame = the JPEG frame header's size); `read_group_data` links the
object to it (`ObjectKind::QuickTime::data_offset`). `Limits::max_quicktime_pixels` caps the
pixels any QuickTime image may declare.

Decoding (`clarisworks_render::pict::decode_picture`, ADR 0021): JPEG (`'JPG '` records and
`'jpeg'` `$8200` images) with `zune-jpeg`; the PDF embeds the JPEG bytes as they are
(`DCTDecode`) and the HTML as `data:image/jpeg`; `cwk images` writes `.jpg`. Codecs without a
decoder (a `$8200` codec other than `'raw '`, `'tiff'`, `'jpeg'`) are not
decoded: the PDF draws a grey outline and warns, `cwk images` keeps the data (`.pdf`, `.bin`,
`.pct`) and says why, so nothing is drawn black (`oxideav-pict` would, upstream P3). Before:
the 46 JPEGs were not found at all and their 12 first pages were blank in the visual check
(`page-1-blank`); after: all 46 decode, the 12 pages show their photos, 4 of them now match.

`'PDF '` records hold a whole PDF document (`%PDF-` header; both private ones parse with
`hayro-syntax` and have one page). The PDF writer embeds page 1 as a vector form XObject
scaled into the QuickTime object's frame (krilla `pdf` feature, ADR 0030), after checking that
krilla takes the document in a throw-away one. Every other output draws page 1 as pixels with
`hayro` (pure Rust, `pict::rasterize_pdf`, ADR 0047), honouring `/Rotate` and the crop box:
HTML at full resolution (300 dpi of the page, or the native pixel size of its largest image
when finer, at most 40 Mpx) or, in the viewer's `FitToFrame` mode, at two pixels per frame
point; Markdown's embedded media, the SVG writer and `cwk images --format png` at full
resolution. A document hayro cannot draw keeps the light grey stand-in. `cwk images` (default)
and the viewer's picture downloads keep the stored `.pdf`. Both private files now match their
previews in the visual check; their HTML pictures match poppler's rendering of the payload
(ADR 0047, Consequences).

## Pictures of inline graphic tokens

A graphic token (0x03 in the text, `TokenKind::Graphic`) points at a graphics group anchored
to that character, so no page layout places it. `Document::inline_pictures(zone_id)` returns
the group's picture objects as `Picture`s, matched by the data offset the graphics parser found
for each (`ObjectKind::Picture::data_offset`, from the blocks after the group: libmwaw
`ClarisWksGraph::readGroupData`). The PDF and HTML pages draw the whole group in the token's
text line, sized by its object bounds ([text-tokens.md](text-tokens.md), "Placement in the
PDF and HTML pages"), instead of after the body. Private test set: in the visual check, 33 of
the 45 pages that lacked one coloured element had such an inline picture.

## Text inside pictures (`picture/pict_text.rs`)

A version 2 picture can draw text with QuickDraw's text opcodes. `picture/pict_walk.rs`
walks every opcode to the end (Inside Macintosh: Imaging With QuickDraw, table A-2: fixed
lengths, length-prefixed reserved and `FontName`/`GlyphState` opcodes, regions and polygons
by their size word, `LongComment`, the long-length `$00D0`–`$00FE` and `$8100`+ opcodes);
the pixel-map opcodes (`BitsRect`, `PackBitsRect`, `DirectBitsRect`, their region forms) end
the walk without a result. `clarisworks::pict_text` then reads, per string: its place, font
(`TxFont`, named by `FontName`), face (`TxFace`), size (`TxSize`) and colour (`RGBFgCol`).

| Opcode | Data | Place of the string |
|---|---|---|
| `$0028` LongText | v, h, count, text | (h, v) |
| `$0029` DHText | dh (unsigned byte), count, text | previous string's place + dh |
| `$002A` DVText | dv (unsigned byte), count, text | previous string's place + dv |
| `$002B` DHDVText | dh, dv, count, text | previous string's place + (dh, dv) |
| `$000C` Origin | dh, dv (words) | what follows is drawn at its coordinates − (dh, dv) |

Places are baselines in the picture's coordinates. Evidence: public `Family and Friends
List`'s notes picture (frame −1, −1 – 234, 452; `Origin` −25, −26) prints "Notes on this File:"
at x 75, baseline 85 and "This sample file …" on 107, the picture's corner at (49, 49).
A `DHText` after a string on the same line stores QuickDraw's width of that string (94 points
for "Notes on this File: " in bold 9); the LaserWriter draws the next string where the
previous ended in its own font (81 points), so the renderer does the same in ours
(`PictTextRun::continues`). Corpus: 7 public pictures in 4 documents and 13 private ones in 7
draw text; all walk to their end.

## Not covered

- Bitmap zones are not PICT: see [bitmaps.md](bitmaps.md) (`Document.bitmaps`).
- Embedded EPS sits where a picture would be: see [postscript.md](postscript.md)
  (`Document.postscript`).
- 7 corpus PICTs (one `FontName` opcode each) do not decode with `oxideav-pict 0.0.8` and are
  written as `.pct`: an upstream length bug, see
  [../learnings/oxideav-pict-bug.md](../learnings/oxideav-pict-bug.md). They are the 7 public
  pictures with text: placed as picture objects, they print their text as text and their
  pixels from a copy with the text and `FontName` opcodes made inert (ADR 0068); inline and
  record pictures still fall back to the placeholder.
- `QTIM 'PDF '` images: only page 1 is drawn (vectors in the PDF, pixels elsewhere, ADR 0047);
  CJK text in an unembedded font with a predefined Adobe CMap draws nothing in the pixel
  outputs (hayro's `embed-cmaps` is left out).
