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

## Spreadsheets

Public, 50 spreadsheet documents (generations 4 and 5; the private set has none). Why our
pages differed from AppleWorks's, before this work (main b2ce4e2), by cause; a document can
have several:

| Cause | Documents | Found from |
|---|---|---|
| cell grid drawn where the document has it off | 45 | display byte (`tables.md`, "Print settings") |
| cell borders not drawn | 43 | `CELL` byte 13 |
| AppleWorks printed several pages; ours went down first, AppleWorks goes across first | 35 | page 2 = next columns, same rows, in every multi-page print |
| row and column headings not printed (they also move every cell and take page room) | 27 / 28 | display bytes |
| right-aligned labels clipped instead of running left over empty cells | 25 | cell alignment |
| dates spelled differently (`08/02/01` for `8/2/01`, `July 07, 97` for `Jul 7, 1997`) | 19 | format codes 5–9 |
| saved print range ignored (we printed every cell from A1) | 16 | print range bytes |
| empty bordered rows and columns trimmed (AppleWorks prints to the cell table's end) | e.g. Checkbook Balancer 1 → 4 pages | `CTAB` bounds, document size |
| default row height not 14 points | 9 | zone bytes 62–63 |
| general numbers without thousands separators | 8 | format flag |
| drawn objects past the cells printed on page 1 instead of their own page | e.g. Mortgage Analyzer | object positions |
| manual row page breaks | 3 | list after the row heights |
| text placed at the row's top instead of its bottom | all | PostScript baselines |
| landscape stationery printed portrait (print record replaced by LaserWriter's defaults, ADR 0039) | 4 | PostScript page size; not changed |

Each fix (ADR 0042), measured on the 94 public spreadsheet and database documents, then all
341 (database numbers do not move: the changes are spreadsheet-only):

| Render | Same page count | Mean layout | Words in order |
|---|---|---|---|
| main b2ce4e2 | 35 | 0.594 | 0.256 |
| + print range, headings, grid flag, across first, bottom baselines, general thousands | 46 | 0.277 | 0.602 |
| + headings drawn before the cells (AppleWorks's drawing order) | 47 | 0.274 | 0.788 |
| + default row height, row page breaks, drawn objects on their page | 49 | 0.269 | 0.816 |
| + borders, right-aligned text running left, printed date spellings | 49 | 0.211 | 0.820 |

All 341 public documents, base (main b2ce4e2, scored the same day) → this render: same page
count 260 → 274, mean layout 0.271 → 0.222, words 0.789 → 0.861; word processing (148,
0.150, 0.971), drawings (68, 0.158, 0.911), databases (8, 0.690, 0.254) and the painting are
unchanged. The private set has no spreadsheet or database and was not rescored.

No document got worse on page count or words; per-document layout rose only where a page
that had not been scored before (our print was shorter) now is (Mortgage Analyzer page 2:
its chart is not drawn yet). Rejected: none.

What is left (words, last render): of 41,524 AppleWorks words, 10,984 are the same word at
the same place drawn again: AppleWorks draws spilling cell text once per cell it covers,
each clipped to that cell, and txtwrite lists every copy. The misses classed "elsewhere in
our document" (4,505), "split differently" (3,962) and "neighbour page" (3,302) are these
copies; we draw the text once and do not copy the repetition, which would duplicate the PDF's
text. Other misses: 689 words not in our document (charts, which we do not draw), 703
punctuation. Layout: the four landscape files printed portrait (0.4–0.8 each), charts.

## Databases

44 public databases: same page count 8, words 0.254, layout 0.690, unchanged by this work.
AppleWorks prints a database in its current layout, record after record; we print a table
of every field. By the record count against AppleWorks's pages:

| Case | Documents | Same page count (ours) |
|---|---|---|
| one page although several records (introduction layout without a body, or a report/list that fits) | 27 | 4 |
| one record per page (form layouts: pages = records) | 10 | 2 |
| several records per page (list layouts: Medical, 1,083 records on 361 pages) | 6 | 2 |
| one record, one page | 1 | 0 |

The layouts are parseable (`tables.md`, "Database layouts": names, parts with heights, the
graphics zone of each layout's objects); the next step is the current layout's id, the field
objects in its graphics zone and drawing each record's body part with the record's values.
