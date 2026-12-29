# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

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
