# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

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
