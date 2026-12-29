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
the caller for other codecs; `clarisworks_pdf::pict::decode_pict` (used by `cwk images` and the
PDF renderer) adds an uncompressed-TIFF decoder (`pict/quicktime_tiff.rs`, TIFF 6.0 baseline
fields 256–279, 284, 320). Before it, those 125 pictures came out as solid black squares; after it,
347 of 349 decoded pictures in those documents have colour (the 2 left are a mostly-black and
a few-colour image, both also so before).

## Pictures of inline graphic tokens

A graphic token (0x03 in the text, `TokenKind::Graphic`) points at a graphics group anchored
to that character, so no page layout places it. `Document::inline_pictures(zone_id)` returns
the group's picture objects as `Picture`s, matched by the data offset the graphics parser found
for each (`ObjectKind::Picture::data_offset`, from the blocks after the group: libmwaw
`ClarisWksGraph::readGroupData`). The PDF and HTML pages draw the whole group in the token's
text line, sized by its object bounds ([text-tokens.md](text-tokens.md), "Placement in the
PDF and HTML pages"), instead of after the body. Private test set: in the visual check, 33 of
the 45 pages that lacked one coloured element had such an inline picture.

## Not covered

- Bitmap zones are not PICT: see [bitmaps.md](bitmaps.md) (`Document.bitmaps`).
- Embedded EPS sits where a picture would be: see [postscript.md](postscript.md)
  (`Document.postscript`).
- 7 corpus PICTs (one `FontName` opcode each) do not decode with `oxideav-pict 0.0.8` and are
  written as `.pct`: an upstream length bug, see
  [../learnings/oxideav-pict-bug.md](../learnings/oxideav-pict-bug.md).
