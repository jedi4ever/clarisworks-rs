# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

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
