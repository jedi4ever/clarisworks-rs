# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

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

## Reading order without libmwaw's picture rule (2026-12-29)

- **Tried:** walking the root graphics zones and emitting every text frame in record order,
  then the body, then the rest in id order.
- **Observed:** 219 of 346 files matched (word processing 139, drawings 79). Most misses had
  extra text, e.g. "Letter Apology" printed "COMPANY NAME" twice.
- **Why:** libmwaw draws groups of frames that sit on one page (and consecutive same-page
  objects of a group) into one generated picture; that text never reaches its text output.
  Adding the rule (`layout/picture_rules.rs`) gave 235; embedded pictures may not join such
  a picture, which gave 249.

## Headers and footers before page frames (2026-12-29)

- **Tried:** emitting the word-processing header/footer text first, then page-placed frames.
- **Observed:** 235 matches either way, but "Olympic Project" and "Rain Forest Project" put
  the header after the first frame in libmwaw's text.
- **Why:** libmwaw's text output writes page-anchored frames before the page's header;
  headers/footers now come after the page frames and before the body.

## Header/footer typed text zones as the page header (2026-12-29)

- **Tried:** treating every text zone typed header/footer as the page header.
- **Observed:** "Newsletter 2": libmwaw prints its footer last, not first.
- **Why:** libmwaw takes headers and footers from the body's sections (page spans); a footer
  that belongs to a later span is only reached by its final flush. Now from the first span.

## Page count from the print record for master pages (2026-12-29)

- **Tried:** using the print record (as libmwaw does for generation 5, whose document header
  it reads at the wrong offset) to count pages, so master-page text repeats per page.
- **Observed:** no change (249); Butterfly, Busy Bees, Calculator Slide and Paper and Pencil 1
  still print "Page of" once where libmwaw prints it twice. Their content fits one page with
  either page height; the second page comes from elsewhere in libmwaw.
- **Why:** not found; removed again to keep the true page setup (document header record).
