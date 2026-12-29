# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

## Reading the v5 DocHeader at offset 8, as libmwaw does (2026-12-29)

- **Tried:** reading the DocHeader at offset 8 for v1–5 and at offset 20 for v6, as libmwaw
  `readDocHeader` does.
- **Observed:** the word 1 that opens the DocHeader is at offset 20 in all 273 v5 files, as in
  v6. At offset 8 a v5 file repeats the generation byte (`05 07 ad 00…`, `05 02 99 00…`). libmwaw's v5 margins therefore come from the
  print record, and in 267 v5 files they disagree with the stored margins (for example 14/14/0/0
  in libmwaw where the file stores 36 pt all round).
- **Why:** v5 has the same 12-byte prefix as v6. The parser reads offset 20 for v5 and v6. The
  page differential reproduces libmwaw's print-record route for v5 only to compare like with
  like.

## A fixed number of blocks between the print record and the DocInfo (2026-12-29)

- **Tried:** finding the DocInfo by skipping a fixed number of length-prefixed blocks after the
  print record.
- **Observed:** the count depends on the generation and varies within v2: 0 blocks (v1, 4
  files), 7 (12 v2 files), 8 (`Namen und Adressen-Standard`, v2), 4 (v4), 3 (v5–6).
- **Why:** the block list is not self-describing. The DocInfo is found from its known size
  before the first `DSET` zone (349 of 349 files). The print record is found by a scan whose
  block chain must land exactly on the DocInfo.

## Treating every font number from 0x4000 as a script font (2026-12-29)

- **Tried:** mapping any v4–6 font-table first word ≥ 0x4000 to a Mac script range for the
  encoding hint.
- **Observed:** 89 v5–6 entries store 0xffff (always with second word 4), for fonts such as
  Geneva, Times New Roman and Symbol. These would have become "script 32".
- **Why:** 0xffff is not a font number. The script ranges are limited to 0x4000–0x7fff, and the
  font name decides otherwise.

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
