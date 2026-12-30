# Comparing AppleWorks's printed pages with ours

How `tools/emulator/compare_pages.py` scores our `cwk pdf` pages against the pages AppleWorks 6
printed in the emulator (ADR 0031, [emulator.md](emulator.md)), why the private set first
scored 0.775 on words, and what changed. Private numbers are counts only, computed on the
emulator host; document ids (`fNNNN`) are the emulator run's, not file names.

## Method

- Per page pair: `layout` (darkness-map difference of the full pages, 0 = same), `size_match`
  (page size within 2 %, landscape turned back) and `words`: the share of AppleWorks's words
  found in the same order on our page (difflib matching blocks).
- AppleWorks's words: ghostscript `txtwrite` on the printed PostScript, split into words by
  `words.py` (`page-NNN.words.tsv`: word, x0, baseline, x1, font, size). txtwrite lists text in
  the order the PostScript draws it.
- Our words: `pdftotext -raw` (drawing order) since this change; before it, pdftotext's
  default reading-order analysis.
- Miss causes: `word_misses.py OUT_DIR` (in the `cwk-visual` image) gives each AppleWorks word
  that is not matched one cause (see its docstring), with the words lost, the mean share per
  page (what the page mean loses) and the documents with the most.

## Why 77.5 % on the private set

Classification of the misses with the old measurement (private, 800 documents, 1,962 pages,
740,085 AppleWorks words, our render from main 720cbb2):

| Cause | Words | Share per page |
|---|---|---|
| same page, out of order: the word is at the same place on both pages (under 6 pt off) | 56,510 | 12.1 % |
| same page, out of order: 1 to 3 lines away | 13,927 | 2.0 % |
| same page, out of order: further away (other column, frame) | 11,649 | 2.9 % |
| same page, out of order: same line, moved along it | 6,899 | 0.9 % |
| punctuation-only token not on our page | 8,024 | 0.8 % |
| not in our document at all | 7,388 | 0.9 % |
| same word, other punctuation | 6,805 | 0.6 % |
| on our neighbour page (page break) | 3,548 | 0.5 % |
| elsewhere in our document | 3,232 | 0.4 % |
| split differently (hyphen, span) | 1,009 | 0.1 % |
| non-ASCII character differs | 288 | 0.0 % |
| in the header/footer margin, not in ours | 35 | 0.0 % |
| extra words of ours (not in AppleWorks's document) | 3,277 | — |

Most misses were the measurement, not the render:

1. **Reading order (18 points).** pdftotext regroups our page into blocks and columns; the
   words are where AppleWorks put them, only listed in another order. With our words in
   drawing order (`-raw`) the private mean is 0.957 instead of 0.775 (order-free word recall:
   0.967), public word processing 0.971 instead of 0.973, public drawings 0.911 instead of
   0.645. Out-of-order misses drop from 88,985 to 72 words.
2. **AppleWorks's word split (1.5 points).** `words.py` started a word at every txtwrite span;
   AppleWorks starts a new `show` at each style change, so a comma or full stop in another
   face became a word of its own (8,069 punctuation tokens touching the previous word, gap
   under a tenth of the font size; 5,762 of them in another font). A span that touches the
   previous word on the same baseline now continues it (`test_words.py`). Private 0.957 →
   0.974 (main's render), punctuation causes 15,214 → 537 words.

Renderer causes found with the fixed measurement:

3. **Line breaks after hyphens.** AppleWorks breaks a line after a hyphen inside a word
   (`self-` / `contained`); we only broke at spaces. Line ends where AppleWorks's last word
   ends in a hyphen and the joined word is one of ours: 2,860 explicit hyphens in 194 private
   documents, 26 in 17 public ones; only 26 private cases look like automatic hyphenation (our
   word has no hyphen), none public. The optional hyphen byte (0x08) does not occur in the
   documents with the most. Fixed (`layout/line_break.rs`): a hyphen with a non-space before
   it and a letter or digit after it is a break opportunity.
4. **Paper (layout, page size).** 63 private documents print on the print record's paper,
   not the `DocHeader` size, and 3 public ones in its landscape orientation (ADR 0039).

## Results

Private, 800 documents (`same page count` stays 797 throughout):

| Render / measurement | Pages with another size | Mean layout | Words, old order | Words, drawing order | Words, drawing order + word split fix |
|---|---|---|---|---|---|
| main 720cbb2 | 204 | 0.111 | 0.775 | 0.957 | 0.974 |
| + paper from the print record | 5 | 0.090 | — | 0.957 | 0.974 |
| + break after hyphens | 5 | 0.087 | — | 0.961 | 0.978 |

Public, 341 documents. Before: main 720cbb2 with the old measurement; main (new measurement):
the same render scored with drawing order and the word split fix; after: this branch.

| Kind | Docs | Same page count | Mean layout before → after | Words before | Words, main (new measurement) | Words after |
|---|---|---|---|---|---|---|
| Word processing | 151 | 148 | 0.151 → 0.150 | 0.973 | 0.973 | 0.973 |
| Drawing | 95 | 68 | 0.158 → 0.158 | 0.645 | 0.915 | 0.916 |
| Spreadsheet | 50 | 35 | 0.594 → 0.594 | 0.217 | 0.257 | 0.257 |
| Database | 44 | 8 | 0.690 → 0.690 | 0.232 | 0.259 | 0.259 |
| Painting | 1 | 1 | 0.000 → 0.000 | 1.000 | 1.000 | 1.000 |
| All | 341 | 260 | 0.272 → 0.271 | 0.763 | 0.792 | 0.792 |

Pages of another size: 364 of 1,535 before and after (the three landscape files were already
counted as turned pages of the same size; their layout difference is what changed).

The public word-processing pages of another size are almost all reduced or enlarged prints
(353 of 357 pages, teacurran `alice_N%` copies: the record's logical paper is 680 × 880 to
1653 × 2139 pt, AppleWorks scales it onto Letter); we write the logical sheet (open, ADR 0039).

What is left on the private set after these fixes (words, share per page):

| Cause | Words | Share per page | Notes |
|---|---|---|---|
| split differently | 8,189 | 1.4 % | decorative script fonts whose glyph boxes leave gaps (AppleWorks side), numbers next to footnote or list labels, remaining hyphen breaks at other points |
| on our neighbour page | 1,368 | 0.2 % | page breaks inside a page (most in one document) |
| elsewhere in our document | 1,229 | 0.2 % | |
| not in our document | 845 | 0.2 % | printed dates (we write the conversion time), page ranges |
| punctuation only | 344 | 0.1 % | Symbol-font bullets |

Rejected: none of the measured changes made a set worse; sorting both sides by position
(line, then x) instead of drawing order scored lower (private 0.842, public word processing
0.916) and was not kept.

## Drawings

Public drawings, 95 documents, before this work (main b2ce4e2, same measurement): same page
count 68, 119 pages scored, mean layout 0.158, words 0.911.

| Cause (base) | Documents | Pages / words |
|---|---|---|
| page count: AppleWorks prints the whole `DocInfo` grid, we stopped at the last object (slide and style templates 1 × 4 whose pages 2–4 show only the master page) | 23 | 65 pages missing |
| page count: second page across not laid out (`Newsletter 3`, 2 × 1) | 1 | 1 page |
| page count: we printed more (crop marks a few points past the edge; group bounds) | 3 | 3 pages |
| page size: a print record of another driver (A4-like 594 × 840) printed on Letter | 1 | 1 page |
| layout: frame fills and borders not drawn (blue bars, boxed labels, framed text) | 21 changed | the largest layout gains below |
| layout: hairlines (8.8 fixed-point width `00 04`, read as 0) not drawn | 45 docs with lines | form lines, tables |
| layout: header and footer in the margins instead of their master-page frames | 2 | `Function Lesson` 0.76 → 0.07 |
| layout: rotated frames drawn upright | 13 | 30 frames |
| layout: linked-text overflow printed on a new page over the canvas | 1 | `Newsletter 1` |
| still open: embedded spreadsheet frames not drawn | 6 | 11 frames (`Business Plan`, `Annual Report`, `Car For Sale Sign`) |
| still open: printed dates (AppleWorks's print day, `12/29/26`) | 24 | one word per slide page |
| still open: charts (2), rotated pictures (2), page numbers starting at 0 (`Business Plan`), text metrics in linked newsletter columns | — | — |

Each change, measured on all 95 drawings (`compare.sh` re-render, no reprint; 185 pages
from the grid change on):

| Render | Same page count | Mean layout | Words |
|---|---|---|---|
| main | 68 | 0.158 (119 pages) | 0.911 |
| + page grid (ADR 0041) | 94 | 0.124 | 0.885 |
| + hairline widths | 94 | 0.121 | 0.885 |
| + frame fills and borders (drawings only) | 94 | 0.097 | 0.885 |
| + header/footer frames, nothing past the grid | 95 | 0.091 | 0.885 |
| + rotated text frames, chain overflow dropped | 95 | 0.084 | 0.885 |

On the 119 page pairs scored before and after: layout 0.158 → 0.092, words 0.911 → 0.926.
The page mean of words drops because the new slide pages hold five words of which one is the
printed date (0.80 each). Remaining word misses (final render, 14,574 AppleWorks words on 179
pages): neighbour page 682 (`Newsletter 1` linked columns, our serif runs wider), split
differently 417, missing 363 (dates, embedded spreadsheets, charts), out of order 127.

Rejected: frame fills and borders in all kinds. Word processing, spreadsheet and database
frames store opaque white fills that AppleWorks does not paint over the page: database
layouts and a letterhead header vanished (database layout 0.690 → 0.743, public
`Letterhead 3` 0.053 → 0.562); kept for drawings only.

Other kinds with the final render (all 341 documents): word processing pages of another size
357 → 4 (Reduce or Enlarge, ADR 0039 addendum; layout 0.150 and words 0.971 unchanged: the
comparison already resized our pages), spreadsheets unchanged (35 same, 0.594, 0.256),
databases 0.690 → 0.691 (six documents +0.005: hairlines of their layouts are now drawn),
painting unchanged. All: same page count 260 → 287, layout 0.271 → 0.258, words 0.789 → 0.791,
pages of another size 364 → 11.
