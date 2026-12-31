# Dead ends

Approaches tried that did not work, with the evidence. Newest first.

## Linkable frames made through AppleScript; page ink as the measure of what prints (2026-12-31)

- **Tried:** making a linkable text frame for a synthetic drawing by choosing Options > Frame
  Links before pasting its text (`drawing_wrap_specs.py links`, `dl_*`), and in a
  word-processing document before pasting a text box (`wb_03`); and, to leave hidden words out
  of the word score, dropping every word whose box has no dark pixel on AppleWorks's page image.
- **Observed:** the pasted frames store text type 0x82 (plain) and print under the rectangle;
  in word processing the menu command fails (-1700). The ink test flagged 31,896 of 319,137
  public words, among them every word of the landscape `alice_landscape` (txtwrite gives its
  turned text no positions) and white text on dark fills.
- **Why:** a pasted string makes a plain frame; the linkable bit is set by the text tool,
  which AppleScript cannot drive, so the rule was confirmed on public files that already hold
  linkable lone frames (`Newsletter 4`, `Newsletter 5`, ADR 0069). Ink is no measure of what
  prints; the PostScript's clips are (`aw_words.print_area`, and clip tracking for frame
  overflow inside the page, still open).

## Database record offsets put down to the replaced print record (2026-12-31)

- **Tried:** explaining `Dark Side`'s records printing 11–12 points lower than ours (and a
  record a page fewer) by the emulator's LaserWriter replacing its print record (ADR 0063's
  "left"), and earlier a records-start-at-the-imageable-area rule (no change).
- **Observed:** the PostScript draws the document's own header (`Name  Rarity  Card Type`,
  Helvetica-Bold 12, baseline 29) at the stored 20-point margin, then the records below it;
  printing the header and starting the parts under it gives 0.255 → 0.050, words 1.000.
- **Why:** the header's descenders are all that shows under the replaced record's clip at
  y 31, so it read as an empty band. Check the `DocInfo` header and footer zones (`cwk
  info`: `header: zone N`) before blaming the printer for an offset (ADR 0068).

## Database page breaks from a repaired print record (2026-12-31)

- **Tried:** using the horizontal resolution when a print record stores 0 dpi vertically
  (three public databases) for the page geometry itself, so the content area starts at the
  printer's imageable area (ADR 0063).
- **Observed:** `Ladies.db` 0.242 → 0.089, but `notsort.db` 0.151 → 0.299 (words 1.000 →
  0.862): with 31 points off top and bottom one record a page fewer fits, while AppleWorks
  prints 27 a page.
- **Why:** AppleWorks breaks those pages by the stored margins and only clips to the
  imageable area. Now the repaired record gives the clip only (`imageable_area`); both
  documents improve (0.024, 0.025).

## Database field faces from the field object (2026-12-31)

- **Tried:** for `Medical CW2DBase` (ADR 0063), Helvetica 12 in each field object's own face.
- **Observed:** 6,454 of the 9,047 printed values in the right face; the face of the field
  drawn before (8,928), with styled values plain (8,985), fits AppleWorks's print.
- **Why:** AppleWorks's PostScript selects each value's font one value late in these files;
  a missing Bookman font (it is not installed in the emulator) does not explain it either:
  18-point field objects still print at 12.

## fantoccini as the e2e WebDriver client (2026-12-30)

- **Tried:** driving chromedriver from the browser tests (`crates/e2e`, ADR 0053) with
  `fantoccini` 0.22.2 without default features (plain HTTP, no TLS).
- **Observed:** every test passed, but `make deny` rejected the tree: fantoccini depends on
  Mozilla's `webdriver` crate (0.54), licensed MPL-2.0.
- **Why:** only permissive licences may enter the tree, test crates included. thirtyfour
  (plain `reqwest` feature) speaks the same protocol with an all-permissive tree and has the
  browser log, actions and frames built in.

## Bookmarks on their own character range (2026-12-29)

- **Tried:** giving a bookmark's style only to its stored range (one character) and using
  the first segment carrying it as its destination.
- **Observed:** in the web page stationery (`Business Classic Web Page` and its 11 siblings)
  all 5 bookmarks sit on a `0x03` inline-graphic token whose graphic draws nothing, so no
  segment carried them: 0 of 5 destinations, and the 5 links to them were dropped.
- **Why:** a bookmark marks a place, not text. It now covers the text from its position to
  the next bookmark; its destination is the first text shown at or after it (5 of 5).

## Marks: libmwaw's v6 layout for v5 lists (2026-12-29)

- **Tried:** reading v5 `MARK` lists with the record layout of libmwaw's `readBookmark`,
  `readURL` and `readDocumentMark` (a `BMkd`/`ULkd`/`DLkd` tag or 0, fixed-size strings,
  an end record).
- **Observed:** the first URL mark of `Business Classic Web Page` has `0000 0015` where the
  tag should be, then the 21 bytes of `http://www.claris.com`; there is no tag. Read as a
  32-bit length and its bytes followed by an anchor word (0, 2 or 3), every list of the 49
  public files validates and the zone is consumed to its last byte.
- **Why:** libmwaw itself stops at v5 lists ("not implemented"). No file has a v6 list
  (private set: 1367 v6 zones, all empty), so v6 lists are not read.

## PDF: first header frame by position (2026-12-29)

- **Tried:** drawing the first text frame typed header (and footer) on every page.
- **Observed:** infinite-mac `Olympic Project` has two header frames (zone 6, 1 byte; zone 13,
  28 bytes with a page-number token) and its `DocInfo` names no header at all; `Rain Forest
  Project` has two headers and two footers. The first-by-position pick drew an empty or
  stale header.
- **Why:** header and footer frames can outlive the setting that shows them. The `DocInfo`
  zone ids decide now; the position fallback is only used when the `DocInfo` did not validate.

## PDF: stored page margins as is (2026-12-29)

- **Tried:** using the `DocHeader` margins unchanged for the PDF page.
- **Observed:** 34 of the 343 files whose print-record paper equals the page store margins
  smaller than the printer's imageable area, mostly 0: teacurran `alice_landscape` (all 0),
  the reduced `alice_NN%` pages (left/right 0), `blank_*` paper sizes. Text ran to the paper
  edge; the saved previews show margins.
- **Why:** ClarisWorks cannot print outside the imageable area. Margins are now widened to
  the print record's insets (18 pt and more) when its paper matches the page.

## PDF tables: column width from every cell (2026-12-29)

- **Tried:** each column as wide as its widest cell text, capped at 180 pt.
- **Observed:** titles and notes in column A (e.g. "Outstanding Accounts Receivable (in
  thousands)" in `Accounts Receivable Aging`) made the column 180 pt wide and were still
  clipped; with three 180 pt columns per page, `Medical CW2DBase For Mac` took 131 pages.
- **Why:** spreadsheet text spills over empty neighbours instead of widening its column.
  Text with an empty right neighbour no longer counts for the width and spills; the cap is now
  144 pt (105 pages for that database).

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

## Scoring Windows-1252 punctuation regardless of context (2026-12-29)

- **Tried:** the first Windows-1252 rule: +2 for every typographic punctuation mark, +1 for a
  letter next to an ASCII letter, −5 for an undefined byte; Windows-1252 wins on a higher
  score.
- **Observed:** on a private set of 1367 Dutch AppleWorks documents (all Mac Roman by
  libmwaw's text), 242 were detected as Windows-1252 and 3 as Shift-JIS. Mac Roman `ë` (0x91)
  read as `‘` 1193 times, `ï` (0x95) as `•` 100 times, option-space (0xca) as `Ê` 871 times.
  Making punctuation context-aware left 13; adding +1 for a no-break space then raised it to
  29, because Mac Roman `†` (0xa0, before dates) is the Windows no-break space; limiting that
  bonus to spaces next to letters left 10, which only a positive-evidence test removed.
- **Why:** Windows-1252 text cannot be told from Mac Roman by a score alone when the Mac
  letters at 0x80–0x9f are Windows punctuation. Real Windows text has lowercase accents at
  0xdf–0xff or an in-word `’` (0x92) and never an undefined byte; requiring that, and a
  Japanese font for Shift-JIS, gives 0 false detections (`docs/format/text-encoding.md`).

## Dropping every inline picture from the after-body flow (2026-12-29)

- **Tried:** in the PDF, drawing the pictures of inline graphic tokens at their paragraph and
  removing all of them from the pictures that flow after the body.
- **Observed:** private visual check: blank first pages went from 12 to 109 and the match count
  fell from 894 to 864. In those documents the body is laid out through its column frames
  (`Document::layout`), not by the reading order, so the inline pictures were drawn nowhere.
- **Why:** only the frames the reading order flows place their inline pictures. Now just
  those pictures leave the after-body flow (`reading_order::inline_picture_offsets`): 910.
- **Later:** inline graphics became runs of their paragraph (`build/inline_objects.rs`), so
  every frame (column chains, text boxes, headers) draws them in its lines and all of them
  leave the after-body flow; `reading_order::inline_picture_offsets` is gone.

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

## Two token decoders (graphics branch vs tokens branch), merged (2026-12-29)

- **Tried:** the graphics branch read the token block as fixed 32/36-byte entries and took the
  chunk descriptors from the next block; the tokens branch also reads the field-name blocks
  that follow the token block when there are field tokens.
- **Observed:** 25 corpus files hold 293 field tokens. Without reading their names the next
  block is not the descriptor block, so those frames fail the chained checks. With the tokens
  branch's decoder all 154 word-processing files match (graphics alone: 153).
- **Why:** libmwaw `readTokens` reads one name block per field token. Kept the tokens
  branch's decoder (`token/`); the graphics one was dropped and its zone-id-for-every-token
  rule replaced by `Token::linked_zone` (footnotes and inline graphics only).

## Main's inline-graphic renderer next to the zone graph (2026-12-29)

- **Tried:** keeping main's `Renderer` (body frame only, inline groups via `ZoneSummary`)
  for word processing and the zone graph only for drawings.
- **Observed:** the renderer alone reached 202 (with tables); the zone graph with the same
  tokens and table grids reaches 287. The renderer never prints page-placed text boxes,
  headers or text zones that only libmwaw's final flush reaches.
- **Why:** both modelled libmwaw's "draw as picture" choice; the zone-graph rules
  (`picture_rules.rs`) cover root groups too. `ZoneSummary` was removed; its tests now assert
  libmwaw's flush of unreached text boxes after the body.

## Bundling Liberation Sans Narrow for Arial Narrow (2026-12-29)

- **Tried:** adding the four Liberation Sans Narrow files next to the bundled Liberation 2 set.
- **Observed:** their licence is GPL-2 with a font exception (Liberation 1.07), not the OFL of
  the other Liberation files.
- **Why:** the crate bundles permissive licences only; narrow names now scale the regular
  family horizontally to 82 % instead (ADR 0016 update).

## Text boxes clipped to their stored height (2026-12-29)

- **Tried:** laying out a placed text box exactly in its frame.
- **Observed:** one-line titles in tight frames vanished ("Certificate 4", "Annual Report"):
  a Liberation line is taller than the Mac font line the frame was sized for, and a block
  drops lines that do not fit.
- **Why:** lone text boxes get a fifth more height (plus 4 points); chains fill whole
  paragraphs and let an oversized first paragraph overflow its frame.

## A header-placement rule for private 0926 from structure alone (2026-12-29)

- **Tried:** finding what sets the one title-page file whose header libmwaw prints at the end
  apart, from the section list and break positions (`ClarisWksText::updatePageSpanList`,
  `sendText`, `ClarisWksParser::newPage` read for the facts).
- **Observed:** 8 of 504 title-page files open with a section break right before the first
  page break and a section starting at it; 7 match libmwaw. 0926 differs from its closest
  twin (0605) only in later sections that keep the title-page flag and carry `first_page`
  values past the page count its breaks give. Reading libmwaw's page-span code predicts the
  header at the break for both.
- **Why not kept:** a rule fitting one file is a guess; the next step is the full-debug
  libmwaw on a synthetic file with 0926's section layout (no private bytes).

## Spreadsheet cell fills without the stored column widths (2026-12-29)

- **Tried:** painting cell fills (`GRPH` styles) into the measured-width grid.
- **Observed:** private visual score 1131 -> 1130: the fills appeared (0652-0655, 0696) but
  in columns sized to their text, so the coloured areas did not line up with the previews;
  one matching file (0657) turned into colour-extra.
- **Why:** kept together with the stored column widths and 14 pt rows, which bring it to
  1132 (0653 and 0654 match).

## TrueType line heights other than each metric rounded (2026-12-29)

- **Tried:** for fonts that are not classic Mac families (Arial, Times New Roman, … drawn
  with Liberation), five line advances besides rounding ascent, descent and line gap each
  to whole points (ADR 0023): the face's fractional metrics, without the line gap, rounded
  without the line gap, each truncated without the gap, and the fractional ascent with the
  sum rounded up.
- **Observed:** private set, stored page count matched / visual match of 1,364 (all with
  the classic Mac metrics and section columns): fractional 1,029 / 1,148; no gap 1,139 / -;
  rounded without gap 1,176 / 1,179; truncated 1,177 / 1,159; sum rounded up 974 / -; each
  rounded 1,173 / 1,199. By dominant font, truncation fits Arial 8–12 page counts best and
  rounding without the gap Times New Roman 12, so no single rule fits all page counts.
- **Why:** each-rounded scores best on the previews and is what QuickDraw's integer
  `FontInfo` does; the page-count differences between the rounding rules are within 4 files.

## Text boxes in their frame plus 2 points, after the Mac metrics (2026-12-29)

- **Tried:** with lines advancing by the Mac metrics, laying a lone text box out in its
  frame plus 2 points instead of 1.2 × height + 4.
- **Observed:** private visual score unchanged (1,199 of 1,364), public 41 of 41, but the
  public `Annual Report` loses its last line ("Chief Executive Officer"): the text wraps
  around the skier's bounding box, not its outline, so it takes more lines than in
  AppleWorks.
- **Why:** reverted; the generous room only shows lines AppleWorks would also have shown
  when our line breaks match.

## Markdown from `FlowDoc` and the PDF paragraphs (2026-12-29)

- **Tried:** writing Markdown from the reading-order layer `FlowDoc` and its `Paragraph`s.
- **Observed:** drawings and AppleWorks 6 column layouts have no flowing body there (their
  frames are placed), so their text was missing; footnote marks are `[n]` text, so a literal
  `[1]` in a letter could not be told apart; inline pictures are decoded pixels without the
  picture's number. Emphasis on punctuation alone (`scheduled**.**`) left 60 literal `*` in one
  corpus letter.
- **Why:** the writer takes zone order from `text_reading_order` and builds its own paragraph
  pieces; lone punctuation keeps the open faces (ADR 0026).

## Saved column starts without frame matching, and overflow slack in the flow (2026-12-29)

- **Tried:** (a) cutting the body at AppleWorks' saved column starts and only breaking there
  in our own page flow (`layout::flow`), with a slack of 0, 12, 36 or 1,000 points that lets
  lines pass the page bottom while a saved start is still ahead; (b) in frame chains, breaking
  at each distinct saved start, repeated starts merged.
- **Observed:** (a) private pages equal to the stored count 1,202 → 1,198 at every slack value
  (5 files one page more, 1 fixed): no mismatching file flows through our own columns, all lay
  the body out in AppleWorks 6 frames. (b) 1,273 but visual 1,210 → 1,205: 13 two-column
  chains lost page 1; 12 have a saved column with 0 lines whose start repeats the next one, so
  merging the starts put all later text one frame early.
- **Why:** the fix is in the frame chain: each paragraph goes into the frame AppleWorks saved
  it in, empty saved columns leave their frame empty (ADR 0029). The flow keeps the plain
  break at a saved start; the slack was dropped.
- **Again with AppleWorks's prints (2026-12-30, ADR 0040):** lines of a saved column stay in it
  up to a fifth of the area past the bottom. Private and public print comparison unchanged to
  the last digit (797 of 800 page counts, layout 0.076, words 0.980): the documents with an
  extra page lay out in frames or have shapes past the stored page count. Dropped again.

## Emulator: printing to an LPR printer captured by the host (2026-12-29)

- **Tried:** a LaserWriter 8 desktop printer of type "Printer (LPR)" at 10.0.2.100, handed by
  QEMU's `guestfwd` to a small RFC 1179 receiver in the container (spike 003).
- **Observed:** a packet capture shows the Mac sending the control-file subcommand line again
  after every acknowledgement and never the file itself; one spooled job did arrive once
  (386,638 bytes of PostScript, the control file as 40 zero bytes) and could not be repeated.
- **Why:** LaserWriter's "Destination: File" writes the same PostScript with the document's
  name and lets the guest see when it is done; the host copies it out of the disk overlay.

## Emulator: AppleScript `print` in AppleWorks 6.0.4 (2026-12-29)

- **Tried:** `print front document`, `print document 1`, `print window 1`, `print alias …`,
  `print … without print dialog`, Finder `print file …`.
- **Observed:** error -10000 ("Can't continue") for every AppleWorks form; the Finder form
  returns without printing anything.
- **Why:** the host drives the print dialog instead (`tools/emulator/print_loop.py`).

## Database records starting no higher than the imageable area (2026-12-30)

- **Tried:** starting a database's records at the printer's imageable top when the stored top
  margin is smaller (public `Dark Side`: list layout, no header, top margin 20; AppleWorks
  prints its first record 11 points lower).
- **Observed:** no public database's score changed: the text area's top already is the stored
  margin there.
- **Why:** dropped (ADR 0044); the offset's source is still unknown.

## Text runs styled from their style chain (2026-12-30)

- **Tried:** giving every v4–6 character run the font, face, size and colour of its style's
  `CHAR` record (through the style chain, ADR 0052) instead of the values the run stores.
- **Observed:** of 9,785 public runs libmwaw dumps, 9,766 store exactly their style's values;
  the other 19 (one stationery database's records) differ only by a font id outside the font
  table, and AppleWorks prints those words in the style's font (Times-Bold).
- **Why:** the run's own values are what prints; only an unknown font id is taken from the
  style. Restyling every run would change nothing else and risks the runs whose style was
  edited after typing.

## AppleScript for tables, styles, fields and slides in AppleWorks 6.0.4 (2026-12-30)

- **Tried** (in the emulator, `guest/probe-scripting.applescript` and `-2`): `make new table`
  (with and without `row count`/`column count`, at the text body, the document or an insertion
  point), `every style` / `every text style` of a document, `set style name of paragraph`,
  `make new field … field type: multimedia field`, `count of slides`, `name of every menu`.
- **Observed:** compile errors (-1753) for the table, style and slide terms; -1700 for menu
  lists; -1701 for `make new field` without its parameters; `count of tables` is 0 even with a
  table on the page; `slides of document` -1728. What works: `make new document` of every
  kind (text, database, presentation), `set text body`, `set font`/`size` of words, `save … in
  file`, `properties of paragraph` (which shows the outline level `pLvl`, label `pLbl` and
  paragraph style name), and `select menu item ("Insert Table" & ASCII character 201) of menu
  "Table"`, which opens the dialog and blocks until the host answers it.
- **Why:** synthetic tables are made through the menu plus host keystrokes
  (`make_docs.sh` + `make_tables.py`); presentations with slide content need the same kind of
  GUI driving (written: `make_slides.py`, ADR 0059). Typing Tab in a new table inserts a tab character in cell A1
  instead of moving to the next cell, so every sample's text sits in A1.

## Error results aligned like numbers (2026-12-30)

- **Tried:** printing `#DIV/0!` right-aligned in a general cell, as numbers are, after the text
  fix from `#ERROR!` (left-aligned) to `#DIV/0!`.
- **Observed:** `Financial Statement Analysis` page 14: AppleWorks prints it at x 237–270 in a
  column from about 216 to 289; right-aligned ours ended at 287 (layout 0.116 → 0.117, words
  0.967 → 1.0).
- **Why:** AppleWorks centres error results in a general cell; centred ours sits at
  236.5–269.6 (`table_cells.rs` `numeric_and_alignment`, test `table_error_test.rs`).
  GUI driving, not written yet. Typing Tab in a new table inserts a tab character in cell A1
  instead of moving to the next cell, so every sample's text sits in A1. Paragraph spacing
  has no dictionary terms either, but its raw codes (`«class pSpa»`, `pSpB`, `pSpA`) work
  (ADR 0057, `docs/learnings/emulator.md`).

## AppleWorks words off the page judged by the printed page's size (2026-12-31)

- **Tried:** leaving out of the print comparison every AppleWorks word whose `words.tsv` box
  lies outside the printed page (`page-NNN.png` size at 150 dpi), to drop spreadsheet text
  continued from the previous page's columns, which txtwrite lists at negative x.
- **Observed:** public word processing fell from 0.979 to 0.915 words found: `alice_N%` and
  other pages printed with Reduce or Enlarge list their words in the unscaled layout (baselines
  down to 7,195 on a 792-point page), so most of their words counted as off the page.
- **Why:** txtwrite gives the coordinates before the print scale. `aw_words.py` now drops only
  words left of or above the page, and right of it only when no word lies below the page's
  bottom (an unscaled page): word processing stays at 0.979 (ADR 0062).

## Wrap gutter above and below an object (2026-12-31)

- **Tried:** growing a wrap object's keep-out box by its gutter on all four sides (ADR 0061).
- **Observed:** public "Business Card 1" (f0049): AppleWorks prints a line 3 pt under a label
  box with a 5 pt gutter at the margin; with the gutter below, ours moved it aside (layout
  0.060 → 0.085). Gutter only left and right, the pen all round: 0.060, and no other wrap
  document changed by more than 0.01.
- **Why:** AppleWorks seems to use the gutter only beside the object; above and below, its
  pen is the limit (`build/wrap_objects.rs` `keep_out`).

## Re-flowing stale saved columns of bodies with inline graphics (2026-12-31)

- **Tried:** dropping a body's saved column starts whenever a saved column's line count is not
  ours (ADR 0061), also for bodies with inline graphics.
- **Observed:** a public body with inline pictures lost its page breaks: our inline heights
  are less sure than AppleWorks's saved columns, so a count off by one there is ours.
- **Why:** kept out: bodies with inline graphics follow their saved columns
  (`build/stale_columns.rs`).

## Re-flowing stale saved columns of AppleWorks 6 files (2026-12-31)

- **Tried:** dropping a body's saved column starts whenever a full saved column's line count
  is not ours (ADR 0061), for files of every version.
- **Observed:** private set (800 AppleWorks 6 word-processing documents): 6 changed by the
  rule, 5 clearly worse (layout up 0.03–0.14, words down to 0.535 in one), none better;
  words 0.987 → 0.982. All 14 public documents it helps were saved by older versions.
- **Why:** AppleWorks 6 saved the layout it prints itself, so a line count that differs is
  our line break that is off, not the saved column; the rule now skips AppleWorks 6 files
  (`columns_may_be_stale`): public unchanged, private back to main's numbers.

## Drawing text frames: wrap decided by the file version (2026-12-31)

- **Tried:** AppleWorks 6 drawings wrap no text frame round the objects in front of them,
  ClarisWorks drawings do (every synthetic AppleWorks 6 drawing printed full width, the public
  ClarisWorks 5 ones wrapped).
- **Observed:** `Newsletter 3` saved again as an AppleWorks 6 file and reopened still wraps,
  and rectangles added through AppleScript to the ClarisWorks 5 drawings `Holiday Letter`,
  `Business Plan` and `Direct Mail` are not wrapped round, while in `Annual Report` and
  `Newsletter 3` they are. Flipping bits of the frame record's byte 3 (the one difference
  between the synthetic frames and the public ones) made AppleWorks 6 refuse to open the file;
  choosing Options > Frame Links changed nothing.
- **Why:** the version does not decide it; what marks every wrapping document measured is
  that it has linked text frames (ADR 0067).

## Thick lines: a symmetric extra point all round (2026-12-31)

- **Tried:** a line's keep-out grown by half its pen plus 1 point on every side from pen 2 on
  (the right edges of `drawing_wrap_specs.py`'s vertical lines fit exactly).
- **Observed:** the right edges of the diagonal lines matched AppleWorks on every line, but
  AppleWorks fits more words left of them (pen 12, gutter 5: 7 lines with another left
  stretch); layout 0.045 → 0.092 there.
- **Why:** QuickDraw's pen hangs right and below its point: only the right and lower reach
  gets the extra point (`wrap_outline::Reach::Square`); with that 7 → 0 lines differ.

## Sheet row numbers spread as LaserWriter prints them (2026-12-31)

- **Tried:** row heading labels of two or more digits drawn with LaserWriter's spread
  (`3.589(10)A`: each digit advanced so the last ends at AppleWorks's laid-out width).
- **Observed:** the glyphs sat exactly where AppleWorks's do, but the public spreadsheets'
  words fell from 0.990 to 0.762: every spread number read back from our PDF as two or three
  words (`1 0`), as `pdftotext` splits glyphs that far apart (AppleWorks's own print reads as
  `10` because its PostScript is converted with a different word-gap rule).
- **Why:** the text must stay one word; the digits keep their own advance, centred on the
  span AppleWorks spreads them over (`heading_labels.rs`, ADR 0070).

## Face extras for every laid-out line, cells included (2026-12-31)

- **Tried:** the underline/outline/shadow line heights (ADR 0070) applied wherever a
  paragraph is laid out.
- **Observed:** `Balance Sheet` lost its underlined `Prepaid Expenses` amounts (words 0.973 →
  0.883 on page 1): a spreadsheet cell gets the row's plain line height, the deeper
  underlined line no longer fitted and the layout dropped it.
- **Why:** AppleWorks keeps a cell's text in its stored row; a cell's single line is now
  never dropped, only clipped to the cell.

## The Arial Narrow documents' "1 pt less" lines (2026-12-31)

- **Tried:** finding a line-height rule behind the 102 private "1 pt less" jumps of f1232 and
  f1233 (`line_offsets.py` calls them Helvetica 12 → 11).
- **Observed:** both are set in Arial Narrow, which the emulator's Mac OS 9 does not have:
  AppleWorks substituted Helvetica and laid the lines out with Helvetica's heights.
- **Why:** an artefact of the emulator's fonts, not of the format; nothing to change.

## Geneva's line heights alone for fonts the Mac lacks (2026-12-31)

- **Tried:** laying the runs of `DANSE.CWK` (ClarisWorks 1; MS Sans Serif, Dauphin, Hancock,
  ShelleyAllegro BT) out with Geneva's line rule but the bundled Sans outline widths.
- **Observed:** the page count became right (3, as AppleWorks), but words fell from 0.740 to
  0.532 and layout rose from 0.358 to 0.511: AppleWorks's lines wrap where Geneva's wider
  advances end (`mother,` alone on a line), ours did not, so every page started at another
  line.
- **Why:** both halves of Geneva are needed; the stand-in takes Geneva's advances measured
  with the ADR 0046 generator too (`MacFont::MissingGeneva`), and then all three pages print
  every word (ADR 0074).

## The first page number in the DocInfo (2026-12-31)

- **Tried:** finding `Business Plan`'s start page 0 in the `DocInfo` (every byte and word
  offset of the 30 public generation 5 files with a page-number token, value = the first
  printed number, and = that number less one).
- **Observed:** no offset matched all 30; the same search over the header area before the
  `DocInfo` found offset 96 (the u16 holds 1 in 272 of 273 generation 5 files, 0 in `Business
  Plan`).
- **Why:** the setting sits with the document header, not with the page grid (ADR 0074).

## The stale-column height check without inline graphics (2026-12-31)

- **Tried:** re-flowing a pre-AppleWorks 6 body whose saved column height differs from ours
  (ADR 0074) while keeping ADR 0061's exclusion of bodies with inline graphics.
- **Observed:** no public PDF changed: `About the AppleScripts`, the file that showed the
  problem, has four inline graphics, as have the web-page and slide stationery it applies to.
- **Why:** the exclusion is lifted; with the measured inline heights (ADR 0061) the re-flow
  made 5 public files closer and two web-page templates a little worse (page 4 starts 10 points
  higher: layout +0.018 and +0.019).

## Printing other drivers' landscape records portrait (2026-12-31)

- **Looked at:** why AppleWorks prints the landscape `Timesheet` stationery portrait (ADR
  0075): its `DocHeader` and its print record are both landscape (792 × 612).
- **Observed:** the record comes from another driver (`iPrVersion` 1024, `wDev` 0); the
  emulator's LaserWriter 8 replaces such records by its defaults (Letter portrait), and
  AppleWorks draws the landscape sheet unscaled on the portrait page, cut at the right.
  `Rain Forest Project` (same driver) prints portrait too; all 60 landscape records
  LaserWriter 8 wrote print landscape.
- **Why not followed:** the orientation depends on the printer chosen at print time, not on
  the file; the document asks for landscape and we keep it (as ADR 0068 keeps the paper).

## A fill rule for unbordered sheet text boxes (2026-12-31)

- **Tried:** telling which spreadsheet text boxes with a solid white fill and no border
  AppleWorks paints (7 of 15 public ones print `1 G … rF`).
- **Observed:** the 8 unpainted ones are mostly page-wide title boxes (648 × 80, 720 × 14,
  1029 × 11) but 108 × 44 is not; neither fill pattern, colour, linkable bit nor size
  separates them.
- **Why:** no rule found; only bordered solid white boxes paint their fill (12 of 12),
  unbordered ones stay unpainted (ADR 0075).

## A4 pages one point high (2026-12-31)

- **Looked at:** `Clients Horizons d'Aventures` printing every line 1 point lower than ours
  once database objects were truncated to whole points (ADR 0075).
- **Observed:** its LaserWriter 8 A4 record stores the 841.89-point sheet as 841 with the
  page 30 points down; LaserWriter prints on a 842-point page with the imageable area 31
  points down. Not a layout fact of the file.
- **Why not changed:** driver rounding of the A4 sheet; moving every A4 page by a point for
  one printer's geometry would be guessing.

## Frame text on whole points (2026-12-31)

- **Tried:** laying a text frame's text out in its bounds truncated to whole points, as every
  drawn object prints (ADR 0077).
- **Observed:** public `Newsletter 3`'s linked columns reflowed round its grey picture box
  (layout 0.060 → 0.085); no document improved.
- **Why:** frame text is placed by the text layout, which already matches AppleWorks's stored
  line positions; only the frame's fill and border move to whole points.

## Pattern phase read from 150 dpi prints (2026-12-31)

- **Tried:** reading a checkerboard's phase per point from the 150 dpi page images of ours and
  AppleWorks's print (`phase.py`).
- **Observed:** a one-point checkerboard aliases at 150 dpi (2.08 pixels a point): ours, drawn
  anti-aliased, reads as grey, so the phase cannot be compared that way.
- **Why:** the phase rule comes from AppleWorks's PostScript (the pattern image's matrix starts
  at the shape's corner), not from the page images.
