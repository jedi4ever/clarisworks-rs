# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

## Bitmap size from the child records (2026-12-29)

- **Tried:** taking a bitmap's size from the last 22-byte child record after the bitmap zone
  (the two 16-bit values at +10/+12, which libmwaw prints as `dim?=` and falls back to when
  the zone has no size at 88).
- **Observed:** they agree with the size at zone offset 88/90 in only 203 of 594 corpus zones
  (for example 30x28 against 93x55 in "Web Page Template Index"; 466x648 against 468x648 in
  the blank painting). The size at 88/90 plus a 2-pixel border fits the pixel block length
  exactly in all 594.
- **Why:** the child records seem to describe something else (a selection or the drawn area);
  the parser reads only 88/90 and ignores the records.

## Depth from bytes per pixel only (2026-12-29)

- **Tried:** depth = pixel block length / (width x height), as one would for 8/16/32 bits.
- **Observed:** fails for 3 corpus bitmaps whose rows are shorter than one byte per pixel
  (one 1-bit 125x185, two 4-bit 63x80) and for odd widths, where rows are padded to an even
  byte count.
- **Why:** rows are `even(ceil(width x depth / 8))` bytes. Trying each depth and requiring a
  unique fit that also matches the colour-map size decodes all 594.

## Patching the oxideav-pict `fontName` length from our side (2026-12-29)

- **Tried:** rewriting the `$002C` length word (12 -> 14) before decoding.
- **Observed:** all 7 failing pictures decode, but finding the opcode needs a full opcode walk;
  a byte search for `00 2c` can hit pixel data.
- **Why:** not done; reported upstream instead (`docs/learnings/oxideav-pict-bug.md`).

## Printing the text of every zone an inline graphic contains (2026-12-29)

- **Tried:** for each graphic token, following the group's zone objects recursively and
  printing every text box found.
- **Observed:** 163 matches instead of 164: `Flyer 3` and `TIFF (IBMpc to Mac).doc -cw` became
  matches, but `Read Me`, `Lab Report` and `Newsletter 2` dropped from Match or Contained to
  Differs (their heading text boxes, e.g. "This Read Me file includes the following information:", are not
  in libmwaw's text).
- **Why:** libmwaw draws a group as one picture when all its objects can be drawn, and text
  inside a picture is not text output. Copying that drawability rule (pictures are never
  drawable, which is why `Flyer 3`'s "Minnesota" box is printed) gives 164.

## A loose Shift-JIS test (2026-12-29)

- **Tried:** Shift-JIS when every frame decodes without error and two thirds of the non-ASCII
  characters are kana/kanji.
- **Observed:** 3 files detected: the 2 Japanese ones and `Clients Horizons d'Aventures`
  (French, Mac Roman), whose `Cat\x8egorie`, `Coordonn\x8es`, `effectu\x8es` are valid
  Shift-JIS pairs (使, 仔, 市).
- **Why:** a Mac Roman accent before an ASCII letter forms a lead + low-trail pair. Real
  Japanese text has many pairs with a trail byte ≥ 0x80 (93 of 161, 18 of 23); the French
  file has 0 of 3. Requiring two such pairs and a quarter of all pairs fixed it.

## Requiring an exact COLM length (2026-12-29)

- **Tried:** accepting a cell-table column zone only when its length is exactly
  `8 + 4 × groups` (OFV's layout), and ending the table walk at the first column that fails.
- **Observed:** 117 tables, all columns valid except one: "Asset Management" (generation 5),
  column 10 has length `0x1c` for one group (first = last = 0), i.e. 16 bytes after the marker
  (`ffffffff 00010000 00000000 700248c0`). The walk stopped there and 7 of 17 fields were lost;
  libmwaw (`readColumnList`, `###COLM` in its dump) loses the same 7.
- **Why:** the extra bytes are not group markers; the chunk starts after the stated length and
  validates. Now the length must be at least `8 + 4 × groups` and the chunks follow it: the 7
  fields come back ("ABC Chair Company", depreciation 4, ...). Cost: this file's text no longer
  equals libmwaw's (text baseline 197 → 196), because libmwaw prints only 10 columns.

## Comparing table CSV cell by cell without normalisation (2026-12-29)

- **Tried:** counting every cell that differs as text between `cwk table` and `mwaw2csv`.
- **Observed:** 39 of 92 tables matched, 1 466 of 27 009 cells differed. Most were libmwaw
  leaving cells empty (formula results equal to 0, booleans, unknown value kinds), `true` vs
  `TRUE`, times as `16:30:00` vs a day fraction, and line breaks libmwaw drops from text.
- **Why:** libmwaw's CSV writes formatted, lossy values. Now: cells empty in libmwaw's output
  count as "only ours", numbers/dates/times compare numerically within the printed precision,
  booleans without case, text without line breaks: 90 of 92 match. The two left are formula
  results that are empty text, which libmwaw prints as `01/01/00` / `00:00:00`.

## Keeping CJK text searchable through the .notdef glyph in PDF (2026-12-29)

- **Tried:** drawing characters the bundled Liberation fonts lack with glyph 0 (`.notdef`)
  while passing the original text to krilla, expecting the ToUnicode map to keep them.
- **Observed:** `lopdf` text extraction of a Shift-JIS test document returned `ok` but not
  `日本`; the PDF maps the single `.notdef` glyph to no text.
- **Why:** a ToUnicode map is per glyph, and every missing character shares glyph 0. Making
  them searchable needs a font that has them (a CJK font, 5–16 MB) or ActualText spans.
  Recorded in ADR 0016; the test now asserts the current behaviour.

## Comparing PDF first pages with the saved previews pixel by pixel (2026-12-29)

- **Tried:** using the 55 AppleWorks 6 preview thumbnails (`cwk images`) as a visual oracle
  for `cwk pdf`.
- **Observed:** the previews are 128 × 128 and show the window, not the page: the 9
  `alice_NN%` files (saved at different zooms) have 8 different previews; all 13 blank
  documents share one empty preview.
- **Why:** a thumbnail of the window at its zoom is no page oracle. Kept for eyeballing text
  flow only (contact sheet), not as an automated gate.

## Requiring a matching size word and end opcode for every picture (2026-12-29)

- **Tried:** accepting a PICT only when its size word equals the stored length and it ends
  with the end opcode (`00 ff`).
- **Observed:** 137 of 143 libmwaw pictures found. Misses: size words `0f84` for a 4002-byte
  picture, `1ace` for 6350 bytes, `0000` for 29 KB; 12 zero bytes after `00 ff`; one picture
  with unrelated bytes after its end.
- **Why:** the 16-bit size word is meaningless for version 2 pictures (Inside Macintosh says to
  ignore it) and ClarisWorks stores padding. Version 2 now relies on its six-byte header;
  version 1 keeps the strict checks. Result: 142 of 143 (the last is an EPS, not a PICT).

## Ordering frames by position to reproduce libmwaw's text (2026-12-29)

- **Tried:** reproducing `mwaw2text` output by concatenating frames in a fixed order of
  positions (`tools/research/frame_order.py`): body only; text boxes + body; header + text
  boxes + body; header + footer + text boxes + body.
- **Observed:** 108, 112, 112 and 115 of 154 word-processing files matched. For example
  "Letter Apology" prints its address text box first even though it is stored after the body.
- **Why:** libmwaw places page-anchored frames using the graphics group zones (frame
  positions on pages), not file order or position type. Needs the graphics layer (roadmap 0.4);
  until then `plain_text` returns the body only and the differential counts "Contained".

## Comparing with whitespace collapsed to single spaces (2026-12-29)

- **Tried:** normalising both texts by collapsing whitespace runs to one space.
- **Observed:** list documents differ only by spacing, e.g. ours "psychology. Identify",
  libmwaw "psychology.Identify"; the raw bytes are `psychology.\rIdentify`.
- **Why:** libmwaw's text generator writes no line break between list-item paragraphs. The
  comparison now ignores whitespace entirely; content and order are still compared.

## Treating page break (0x0b) as a removable control byte (2026-12-29)

- **Tried:** dropping every control byte below 0x20 except tab, LF and CR.
- **Observed:** "you like.Sales Representative" vs libmwaw "you like. Sales Representative";
  the byte between is 0x0b.
- **Why:** libmwaw's text output ends the line at a page break. Now rendered as a newline.
