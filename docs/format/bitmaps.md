# Painting bitmaps

Painting documents (header kind 4) and paint frames inside other documents store their pixels in
a bitmap zone: a `DSET` zone of kind 4, then a colour-map block, then a pixel-data block.
`bitmap/` reads them into `Document.bitmaps`; `cwk images` writes `<name>-bitmap-<n>.png`.

**corpus:** 594 bitmap zones in 75 files (1 painting document, `blank_painting_6.2.9_osx.cwk`;
the rest are paint frames in drawings, stationery and web-page templates). All 594 validate.

## Zone (`bitmap/zone_header.rs`)

Offsets from the `DSET` tag. Facts: libmwaw `ClarisWksDocument::readDSET` (common zone header),
`ClarisWksGraph::readBitmapZone` (size at 88); corpus: holds for all 594 zones.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | `DSET` |
| 4 | 4 | zone size (bytes after this field); 274 in every corpus zone |
| 8 | 2 | child record count N (2 in every corpus zone) |
| 10 | 4 | flags (`ffff 0000`) |
| 14 | 2 | child record size (22) |
| 16 | 2 | header size (218) |
| 18 | 2 | flags |
| 20 | 1 | zone kind: 4 = bitmap |
| 22 | 2 | zone id |
| 88 | 2 | rows − 2 (signed) |
| 90 | 2 | columns − 2 (signed) |
| end − (N+1)×22 | | child records (libmwaw `BitmapDef-<n>`); not used, see DEAD-ENDS |

Validation: zone size = 12 + N × child size + header size (libmwaw `readDSET` checks a weaker
inequality; the equality holds for all 594); the zone fits in the file; both size fields are
1..32767. The stored size excludes a one-pixel border, so width = columns + 2 and height =
rows + 2 (libmwaw comment "we must add 2 to add the border"; corpus: the pixel block length
fits these sizes exactly for all 594). Version 1 stores the size elsewhere (libmwaw) and no
corpus file has a version 1 bitmap, so version 1 zones are skipped.

## Colour map (`bitmap/color_map.rs`)

Right after the zone. libmwaw `ClarisWksGraph::readBitmapColorMap` (`Entries(BitmapColor)`).

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | block length L (0 = no map) |
| 4 | 4 | unknown |
| 8 | 4 | highest index H |
| 12 | 8 × (H+1) | entries: index (2), red, green, blue (2 each; the high byte is the 8-bit value) |

Validation: L = 8 + 8 × (H + 1) and each entry's index equals its position. **corpus:**
maps of 2 entries (black and white or direct-colour bitmaps), 16 and 256 entries.

## Pixel data (`bitmap/pixel_layout.rs`)

A 4-byte length then the rows, top to bottom (libmwaw `ClarisWksGraph::readBitmapData`,
`Entries(BitmapData)`). There is no depth field: the depth follows from the block length.
Rows are padded to an even number of bytes.

| Depth | Pixel | Corpus zones |
|---|---|---|
| 1, 2, 4, 8 | index into the colour map, high bits first; map has 2^depth entries | 1, 0, 2, 489 |
| 16 | RGB 5-5-5, high bit unused; map of at most 2 entries | 97 |
| 32 | unused byte, R, G, B; map of at most 2 entries | 5 (all AppleWorks 6) |

The parser accepts a bitmap only when exactly one depth gives `even(ceil(width × depth / 8)) ×
height` = block length and suits the map size (corpus: exactly one fits for all 594). Facts for
16 and 32 bits: libmwaw `ClarisWksGraph::sendBitmap` (5-bit channels; 32-bit taken as an RGB
value); corpus: checked visually on a contact sheet of all 247 distinct bitmaps (no shear, no
colour shift) and against the drawing's saved preview. libmwaw treats rows shorter than one byte
per pixel only as 2- or 4-bit and skips the 1-bit corpus bitmap (a 125x185 skier in "Annual
Report"), which decodes cleanly as 1-bit with the even-row rule.

`Bitmap::to_rgba` expands to 8-bit RGBA (5-bit channels as `c << 3 | c >> 2`, alpha 255).
Indexes past the end of the map come out transparent.

## Paint frames

A paint frame (a `Zone` object of kind painting in a drawing, word-processing document,
spreadsheet or database layout, or an inline graphic) shows its bitmap at one pixel a point,
starting inside the one-pixel border, cut at the frame's right and bottom edges; it is not
scaled to the frame (ADR 0068). Evidence: the public stationery introductions' tool icons are
38 × 38 bitmaps (a 22-pixel icon in the top-left corner) in 21 × 21 frames, and AppleWorks
prints the icons 21 points wide (`Collection`, `Family Medical Records`, …). Corpus: 189 public
frames are their bitmap less the border (a scale of about 1 % before), 404 smaller; none is
larger; no private document has a paint frame. Renderer: `build/paint_frame.rs`.
