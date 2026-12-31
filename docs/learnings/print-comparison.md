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

## Word layout: positions per line (ADR 0040)

Our lines against AppleWorks's, per printed line (`line_offsets.py`, `line_stats.py`,
`run_widths.py`; the measured model is in `docs/format/text-measure.md`). Private set, 123,606
matched lines in 638 documents with pages of the same size:

| Measure | main b2ce4e2 | this branch (ADR 0040) |
|---|---|---|
| baseline within half a point of AppleWorks's | 73.5 % | 79.9 % |
| baseline 6 points or more off | 18.8 % | 11.6 % |
| first word of the line at AppleWorks's line start (within 3 points) | 85.0 % | 89.1 % |
| line advance equal to AppleWorks's (consecutive line pairs) | 96.0 % | 97.1 % |
| first line of a page on AppleWorks's baseline | 96.5 % of pages | 96.5 % |

The line heights were right; the lines broke elsewhere, because AppleWorks lays text out with
whole-point glyph advances (QuickDraw, fractional widths off; LaserWriter stretches each run
to that width with `ashow`). Where rounded Liberation widths give AppleWorks's run widths
exactly (Arial 9 and 10), a whole-line jump follows 0.3 to 0.5 % of the lines; Times New
Roman 11 and 12, whose Mac hinted widths differ by a point for some glyphs, still 5 %.

Kept and rejected, each measured on both sets:

| Change | Private: same pages, layout, words | Public word processing | Public all | Kept |
|---|---|---|---|---|
| main b2ce4e2 | 797, 0.087, 0.978 | 148, 0.150, 0.973 | 260, 0.271, 0.792 | |
| whole-point glyph advances | 797, 0.076, 0.980 | 148, 0.139, 0.973 | 260, 0.264, 0.792 (drawings 0.916 → 0.919 words) | yes |
| lines of a saved column stay in it past the bottom | unchanged | unchanged | unchanged | no (DEAD-ENDS) |
| no textless pages past the stored count; dates `m/d/yy`; ours rendered at the print moment | 799, 0.076, 0.980 | 148, 0.139, 0.973 | 260, 0.264, 0.793 (drawings 0.928 words) | yes |
| Mac font advances and line heights measured in the emulator (ADR 0046), Times New Roman, Arial, Times, Helvetica | 799, 0.062, 0.981 | 148, 0.127, 0.974 | all kinds equal or better | yes |
| + the paragraph mark's style counts for the last line's height | 799, 0.060, 0.981 | 148, 0.127, 0.974 | equal or better | yes |
| + Palatino, Courier, Courier New, Geneva, New York, Georgia, Verdana, Trebuchet MS, Comic Sans MS | 799, 0.059, 0.980 | 148, 0.126, 0.974 | spreadsheets 0.822 → 0.818 words (Geneva) | without Geneva |
| + the same without Geneva (shipped) | 799, 0.060, 0.980 | 148, 0.126, 0.974 | spreadsheets 0.210, 0.822; drawings 0.081, 0.963 | yes |
| main 182f435 (embeds, PDF pictures merged; c3ae2b6 the same) | 799, 0.076, 0.980 | 148, 0.136, 0.976 | drawings 0.063/0.980, spreadsheets 0.210/0.823, databases 0.160/0.955 | |
| ADR 0046 merged with it | 799, 0.060, 0.980 | 148, 0.124, 0.976 | drawings 0.060/0.980, spreadsheets 0.209/0.823, databases 0.154/0.956 | yes |
| + a lone text box saved as one line per paragraph widens to hold it (ADR 0046, 5) | unchanged | unchanged | drawings 0.059/0.981 | yes |
| main bf3f96d (re-scored) | 799, 0.058, 0.987 | 148, 0.117, 0.979 | drawings 0.059/0.981, spreadsheets 0.204/0.827, databases 0.154/0.956 | |
| line spacing as AppleWorks prints it (ADR 0057) | 799, 0.058, 0.987 | 148, 0.116, 0.979 | drawings 0.056/0.982, spreadsheets and databases unchanged | yes |

ADR 0057 (line spacing): baselines within half a point, private 89.9 % → 90.0 %, public
55.7 % → 56.0 % (line advance equal 87.7 % → 87.9 %); on the 69 synthetic spacing documents
20.7 % → 96.9 %. Few private documents space their lines (4 changed, all better); public 21
better, 2 worse by layout only, words unchanged, neither from the rule: in f0219 (a press
release) our 1.5-line steps are now AppleWorks's 16, which uncovers a 6 pt gap above the
title and text that AppleWorks wraps around a spreadsheet frame and we run under it (the old
18 pt steps had hidden both); f0149 (a job application drawing) has inline radio-button
graphics that AppleWorks counts 10 pt tall (its double-spaced lines step 23 = 3 + 10 + 10:
the zone's origin down to the oval's bottom at 9, plus a point, perhaps its pen) where we take
the oval's own bounds (2 to 9, 7 pt, under Helvetica 9's ascent of 8), so ours step 19 (old
multiplication: 22); a lead for inline graphics, not changed here. f0252's page 2 starting
24 pt low is not spacing: AppleWorks saved its first column 623 pt tall in a 648 pt text area
and, printing, fits one more paragraph on page 1 than the saved column start
(`stored_columns`) that we follow.

ADR 0061 (word-processing layout: wrap, inline graphics, stale columns, script lines, large
Geneva and Palatino) against main a7ec4bc: public word processing 148 → 150 same pages, layout
0.116 → 0.102, words 0.979 → 0.981; drawings 0.056 → 0.055; spreadsheets and databases
unchanged; public documents better / worse (layout 0.02 or words 0.01) 23 / 0; baselines within
half a point (public) 56.0 % → 59.4 %, first line of a page 70.6 % → 74.1 %. f0219 (press
release) 0.245 → 0.068 (20 of 27 lines within half a point, was 5); f0149's inline radio
buttons step 23 as AppleWorks's; f0252 0.268 → 0.042 (page 2 starts where AppleWorks's does).
Private (800 AppleWorks 6 word-processing documents, same pages 799 → 799, layout 0.058 →
0.058, words 0.987 → 0.987): 8 documents changed, all by less than 0.01 (none better or worse
by the 0.02 / 0.01 bar); baselines within half a point 90.0 % → 90.1 %, "1 pt less" jumps
770 → 764. A first full run with the stale-columns rule for every version scored words 0.982
there: 5 documents worse and none better, all from re-flowing AppleWorks 6's own saved
columns, so the rule is now kept to files saved before AppleWorks 6 (`docs/DEAD-ENDS.md`).

ADR 0064 (irregular wrap follows the outline) against main d109a75 (scores of f7eac44, no
rendering change since): on the 30 synthetic irregular-wrap documents AppleWorks 6 printed
(`wrap_shapes_specs.py`), layout 0.123 → 0.045, words 0.999 both, 21 changed, 18 better, none
worse. Public unchanged: word processing 150 of 151 same pages, layout 0.083, words 0.981;
drawings 95 / 0.055 / 0.983; spreadsheets 49 of 50 / 0.080 / 0.989; databases 44 / 0.148 /
0.956; 0 documents changed. Private 800 unchanged at 799 / 0.058 / 0.988, 0 changed, line
statistics identical. Only 2 public files use irregular wrap, on a chart and a database
layout's objects, and no private file sets wrap at all.

ADR 0067 (text frames wrap only in documents with linked frames; thick lines) against main
c1aa313, re-scored the same way (public as in the 0064 row but databases 44 / 0.045 / 0.993
after ADR 0063; private 799 / 0.058 / 0.988). Synthetic documents
AppleWorks 6 printed (`drawing_wrap_specs.py`): 7 drawings with a wrap object in front of a
text frame, layout 0.180 → 0.031 (AppleWorks wraps none of them; all 6 with wrap set better);
32 thick-line documents 0.033 → 0.029, the lines whose right-hand stretch starts elsewhere
than AppleWorks's 159 → 12. Public: drawings 95 same pages, layout 0.055 → 0.054, words
0.983 → 0.982; spreadsheets 49 of 50, 0.080 → 0.080, words 0.989 → 0.990; word processing
and databases unchanged (150 of 151 / 0.083 / 0.981; 44 / 0.045 / 0.993). 4 documents
changed: f0036 (`Annual Report`, two linked columns now round its chart) 0.095 → 0.072,
f0189 (`Newsletter 3`, a column now below a rectangle) 0.117 → 0.060, f0226 (`Purchase
Order`, no links: its notes and shadowed title no longer pushed out of their frames) 0.137 →
0.072 and words 0.797 → 1.000; f0187 (`Newsletter 1`) layout 0.096 → 0.089 but words 0.673
→ 0.559: its columns now skip the lines beside two turned text frames as AppleWorks's do
(region word counts of page 2 match AppleWorks's: 18 against 18 where main had 75), but
AppleWorks prints the text the shorter columns cannot hold below the page edge, where
`words.tsv` still counts it (248 words at y 700–1100 on a 792-point page), while our drawing
drops a chain's overflow (ADR 0041); main ran that text in the columns, so it matched more
words. Private 800: 799 / 0.058 / 0.988, 0 documents changed (no private object sets wrap).

The ADR 0046 rows were scored on the current golden words (regenerated 09:06, 2026-12-30),
main 485d84e re-scored the same way: private 799, 0.076, 0.980; public word processing 148,
0.139, 0.973; drawings 0.083/0.963, spreadsheets 0.211/0.822, databases 0.691/0.259. Per line
(private, `line_stats.py`): within half a point 79.9 % → 89.9 %, 6 points or more off 11.6 %
→ 4.5 %, whole-line jumps 1,372 → 403, "1 pt less" jumps 1,152 → 765
(`docs/format/text-measure.md`). Documents better / worse (layout 0.02 or words 0.01)
against main 182f435: public 56 / 11, private 101 / 3; each of the 14 in ADR 0046
(Consequences). Ten are `pdftotext` taking our tighter (now AppleWorks's) word gaps or spread
letters differently while the layout difference falls: seven public stationery drawings
(`2. Click` read as `2.Click`) and three private files. Four public word-processing files
score worse by layout only, from errors of ours that the corrected breaks uncover: 1.5-line
spacing (AppleWorks 19 pt for Arial 12, ours 21; two files), a page that starts 24 pt low
(as in main) and one file whose baselines all moved nearer AppleWorks's. Before ADR 0046's
decision 5, five public "Index" stationery drawings also lost a title word that AppleWorks
prints over its box's edge (200 pt of title in 195.5).

Page counts: the two private documents fixed carried shapes one and two pages below the page
count AppleWorks stored and printed. The one left (f0040) runs five words into a second frame
of its chain where AppleWorks's last line still fit; AppleWorks printed one page although the
stored grid says two.

### Remaining word misses

`word_misses.py` used to call a word "split differently" when its letters appeared anywhere
inside a word of ours: two thirds of the "other" splits were one or two characters found
inside an unrelated word. A split now has to start or end a longer word of ours (two
characters or more) or join two of ours; words found only inside another get their own cause.
Private, 730,878 AppleWorks words, main b2ce4e2 → this branch:

| Cause | Old classification | New classification |
|---|---|---|
| split differently | 8,189 → 6,926 | 6,097 → 4,861 |
| inside a longer word of ours | – | 2,973 → 2,908 |
| elsewhere in our document | 1,229 → 1,201 | 1,064 → 1,060 |
| missing from our document | 845 → 769 | 845 → 769 |
| on our neighbour page | 1,368 → 1,354 | 652 → 652 |
| punctuation only | 344 → 330 | 344 → 330 |

What the splits are (`split_kinds` analysis on the emulator host, this branch, counts only):

- **Measurement artifacts, not renderer issues:** 2,157 AppleWorks words whose neighbour on the
  line is under a quarter em away (txtwrite starts a new span at a style change or a glyph-box
  gap; most in Arial and in two documents set in a decorative script font, whose fragments
  also make up the "inside a longer word" count of f0908 and f1221, BertramLET). These cannot
  be told from real spaces (a Times New Roman space is a quarter em), so `words.py` keeps them
  apart.
- **Line breaks at hyphens:** 1,257 where ours holds `self-contained` and AppleWorks broke
  after the hyphen, 362 the other way round: the line was a few points longer or shorter in
  ours (the hinted widths above), not a missing break rule.
- **Numbers and labels:** 877 (612 single digits) that start or end a longer word of ours;
  not split further (footnote or list numbers next to text, or chance matches of digits).
- **Missing from our document:** 769, most in one long document (f0409, 104) and its printed
  page ranges; the printed dates no longer count.

## Spreadsheets

Public, 50 spreadsheet documents (generations 4 and 5; the private set has none). Why our
pages differed from AppleWorks's, before this work (main b2ce4e2), by cause; a document can
have several:

| Cause | Documents | Found from |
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

## Spreadsheet fidelity (ADR 0062)

Main a7ec4bc re-scored first (hard links to the goldens, `--cpus=6`), then each step on the
50 public spreadsheets, then all kinds. The 50 spreadsheets ranked by their share of the gap
(pages × layout, missed words): `Home Inventory` (28 pages, every second one scored 1.0: the
footer in the margin with `12/29/26` where AppleWorks prints `December 29, 2026` inside the
text area), `Sales and Marketing Budget` (32), `Launch Schedule` (20), `Financial Statement
Analysis` (18), `Event Budget`, `Weekly Planner`, `Writing Styles Matrix`, `Home Budget`. The
causes, by eye on AppleWorks's page above ours and from the PostScript (clip rectangles, line
widths), are in ADR 0062's table.

**Measurement first.** 26 % of AppleWorks's spreadsheet words are copies (spilling text is
drawn once per cell it covers, txtwrite lists each) and text continued from the previous
band's columns is drawn left of the page; neither is visible. `aw_words.py` counts a word at
the same place once and drops words wholly off the page (DEAD-ENDS: judging "off" by the page
size broke scaled pages). Main re-measured: spreadsheets 0.827 → 0.925 words, drawings 0.982 →
0.983, the other kinds unchanged.

| Render (public spreadsheets, 50) | Same pages | Layout | Words |
|---|---|---|---|
| main a7ec4bc, words as before | 49 | 0.204 | 0.827 |
| main a7ec4bc, words as printed | 49 | 0.204 | 0.925 |
| + spill across bands, header/footer in the text area, date format, print-range objects, times | 49 | 0.138 | 0.967 |
| + 1-point slack, last stored cell | 49 | 0.120 | 0.989 |
| + hairline borders, raised headings | 49 | 0.085 | 0.988 |
| + objects on one strip, text-box borders (and inline paint frames) | 49 | 0.081 | 0.989 |

(The second and third rows were scored with intermediate versions of the word filter; the
first, second and last rows are the same tools as the all-kinds table below.)

All public kinds (documents; same page count, mean layout, words), main re-scored with the
final word count → this branch:

| Kind | main a7ec4bc | ADR 0062 |
|---|---|---|
| Spreadsheet (50) | 49, 0.204, 0.925 | 49, 0.081, 0.989 |
| Database (44) | 44, 0.154, 0.956 | 44, 0.148, 0.956 |
| Word processing (151) | 148, 0.116, 0.979 | 148, 0.097, 0.979 |
| Drawing (95) | 95, 0.056, 0.983 | 95, 0.056, 0.983 |
| All 341 | 337, 0.131, 0.967 | 337, 0.104, 0.975 |

73 public documents better (layout −0.02 or words +0.01), one worse: `Timesheet` 0.623 →
0.645 (hairline borders), a landscape stationery AppleWorks prints portrait (ADR 0039), so its
page is not comparable anyway. Word processing gains from the paint frames inline in text:
the twelve web page templates (`Business`, `Personal` and `School` × Classic, Elegant, Hip,
Pro Web Page) 0.55–0.74 → 0.12–0.29 per document; and from the date format (`Letterhead 4`,
`Letterhead 5`, `Resumé Cover Letter`; the database `Names and Addresses` words to 1.000). The one-page
stationery database introductions 0.17–0.19 → about 0.05 (their toolbar icons).
Private 800 (word processing, re-measured with the same word count): same page count 799 →
799, layout 0.0577 → 0.0576, words 0.9877 → 0.9881; 23 documents better, none worse.

Databases: `Medical CW2DBase` (361 of the 486 database pages, 84 % of the remaining layout
gap) prints its field values in Helvetica and some bold where its generation 2 field font
number (14, Bookman) says otherwise, while its labels (numbers 20 and 21) print in Times;
solved by ADR 0063 (below, "Database field fonts and page clip").

What is left on spreadsheets: `Timesheet` (portrait print); heading labels letter-spaced by
AppleWorks (`1 0`); text boxes' own text layout in sheets (`Gradebook`); pictograms; the 1-point
cell origin inside the text area.

## Databases

44 public databases. AppleWorks prints a database in its current layout, record after record
(ADR 0044, `docs/format/database.md`); we printed a table of every field with all layouts'
objects over it. Rescored against the regenerated goldens (words.py of 09:06), all kinds:

| Kind | Before: same pages, layout, words | After |
|---|---|---|
| Database (44) | 8, 0.691, 0.259 | **44**, **0.160**, **0.955** |
| Drawing (95) | 95, 0.083, 0.963 | 95, 0.083, 0.963 |
| Spreadsheet (50) | 49, 0.211, 0.822 | 49, 0.211, 0.822 |
| Word processing (151) | 148, 0.139, 0.973 | 148, 0.139, 0.973 |

By case: 27 documents print one page although they hold several records (introduction
layouts with a header taller than the page, reports that fit), 10 one record per page, 6
several per page (`Medical CW2DBase`: 1,083 rows, 361 pages), 1 a single record; all 44 page
counts match. 39 of 44 find at least 0.95 of AppleWorks's words in order; 18 have a layout
difference under 0.1.

What made the difference, in order of effect: the current layout and its parts (pages), the
record list (found set and order: `Cash Receipts` prints 11 of 17 rows), the layout's own
objects per part instead of every graphics zone, field values in the field object's format,
the origin at the stored margins (`Cash Receipts`' title lies above the imageable area and is
lost in AppleWorks's print too) or the `DocHeader`'s second margins (`Clients`: 43/43),
painting non-white label frames, cutting objects that span parts to each band (`Membership
Database`'s backdrop, `Sales Report`'s rules), sub-summaries and the grand total.

Remaining, worst first: `差込データ` (0.741; Japanese text through a Shift-JIS font and a
label layout AppleWorks prints from a different origin), `Family and Friends List` (0.593,
words 0: its notes layout is a PICT of text, which AppleWorks prints and we do not decode),
`Dark Side` (0.26: AppleWorks starts the first record 11 points lower than the stored 20-point
top margin; a records-start-at-imageable-area rule changed nothing and was dropped), the
introduction layouts (about 0.2 each: the tool icons are inline pictures inside their text
frames, which this path does not lift yet), fonts AppleWorks's emulator replaced (Bookman →
Helvetica in `Medical CW2DBase`; ADR 0063 found the real rule, next section).

## Database field fonts and page clip (ADR 0063)

Rescored on tatoine against the same goldens, all 341 public documents (score dirs with hard
links to the goldens, `compare.sh` capped at 6 CPUs):

| Kind | Before: same pages, layout, words | After |
|---|---|---|
| Database (44) | 44, 0.148, 0.956 | 44, **0.045**, **0.993** |
| Drawing (95) | 95, 0.055, 0.983 | unchanged |
| Spreadsheet (50) | 49, 0.080, 0.989 | unchanged |
| Word processing (151) | 150, 0.083, 0.981 | unchanged |
| Painting (1) | 1, 0.000, 1.000 | unchanged |

Per document (layout, words): `Medical CW2DBase` 0.174 → 0.039, 0.951 → 1.000 (field fonts,
clipped long values); `Ladies.db` 0.242 → 0.024 and `notsort.db` 0.152 → 0.025 (page clip
at the imageable area of a print record with 0 vertical dpi); `ClarisWorks AppleEvents
List` words 0.957 → 0.965; `Making a Presentation` 0.092 → 0.106, words 0.920 → 0.982 (its
last page: AppleWorks prints that record smaller so its long value fits; ours now shows the
clipped lines; under the +0.02 bar). No other public document changed. Private 800 (all word
processing): our PDFs are byte for byte the same as before for all 800 (`CWK_NOW` fixed),
so their scores cannot move.

How the rule was found: the PostScript's font selections per value, matched to field boxes
through `words.tsv` (9,047 values), and patched copies of public databases printed in the
emulator (field font number, size, face; with and without styled values). Method notes:
compare faces per printed value in drawing order, not per field (the face lags one value
behind); `print_batch.sh` with four variants per boot takes about six minutes.

Left on databases, worst first: `Dark Side` (0.255) and `Collection` (0.17 a page): the
emulator's LaserWriter replaced their print records (stored insets 18–20 points, printed
30/31), which moves `Dark Side`'s records 11 points down and cuts `Collection`'s title:
printer-dependent, not in the file; `差込データ` (0.741), `Family and Friends List` (0.593,
a PICT of text), the introduction layouts' tool icons (about 0.05 each).

## Face line heights, sheet headings, page clip (ADR 0070)

Rescored on tatoine against the same goldens (base: main `ef535dc`, re-scored first):

| Kind | Before: same pages, layout, words | After |
|---|---|---|
| Word processing (151) | 150, 0.079, 0.981 | 150, **0.042**, 0.981 |
| Spreadsheet (50) | 49, 0.080, 0.990 | **50**, **0.049**, **0.993** |
| Database (44) | 44, 0.041, 0.996 | unchanged |
| Drawing (95) | 95, 0.052, 0.982 | unchanged (5 documents ±0.003) |
| Private (800, word processing) | 799, 0.058, 0.988; 90.1 % of lines within half a point | 799, **0.055**, 0.988; **93.5 %** |

Public: 75 documents changed, none worse by the bar (layout +0.02 or words −0.01); the
largest rises are `Resumé 2` 0.172 → 0.186, `Business Elegant` 0.085 → 0.088 and `Writing
an Essay` 0.116 → 0.117. `Resumé 2` and the private f1208 (0.148 → 0.168, exactly the bar)
are the same case: their faced lines now step like AppleWorks's, which removes a 1- or
2-point error that used to offset part of an older gap above them (`Resumé 2`: its last
lines 11 points low as before, no longer 9; f1208: a Helvetica 12 block 4 points low, then 2
a line; not explained yet). Private: 82 documents changed. Private line jumps: "1 pt less"
764 → 296, "1 pt more" 267 → 189.

| Document | Layout | Words | Cause |
|---|---|---|---|
| ten teacurran `alice_N%`, `alice_4`, `alice_landscape` | 0.080–0.183 → 0.017–0.030 | 1.000 | the page cut to the imageable area (zero stored margins) |
| 28 spreadsheets with headings (`Financial Statement`, `Cashflow`, `JIAN …`) | about 0.085 → 0.040 | – | headings drawn as AppleWorks draws them, labels at its places |
| `JIAN Invoice` | 0.085 → 0.041 | 0.916 → 0.981 | the same |
| `Lease vs Purchase` | 2 pages → 1 | – | its chart pictograms no longer flow onto a page of their own |
| 28 other word-processing documents (`Resumé 1` 0.103 → 0.057) | – | – | underline, outline and shadow line heights |

Page-weighted layout gap: word processing 82.2 → 44.4, spreadsheets 20.0 → 12.2. Left in
word processing: `alice_10%` (AppleWorks prints the 10 % sheet unscaled, a few words a page;
words 0), `alice_chalk` (0.102 × 62), `About the AppleScripts` and `Rain Forest Project`
(justified lines break elsewhere: font widths), `DANSE.CWK` (a page more), `書中見舞` (no
Japanese glyphs). Spreadsheets: `Sales and Marketing Budget` (0.046 × 32 pages). Private:
lines in fonts the emulator lacks (Arial Narrow, f1232/f1233), the "one line more/less"
jumps (253/158; line breaks).

## Database headers, picture text, paint frames (ADR 0068)

Rescored on tatoine against the same goldens, all 341 public documents (base: main c1aa313,
re-scored first: the same numbers as above):

| Kind | Before: same pages, layout, words | After |
|---|---|---|
| Database (44) | 44, 0.045, 0.993 | 44, **0.041**, **0.996** |
| Drawing (95) | 95, 0.055, 0.983 | 95, **0.053**, 0.983 |
| Spreadsheet (50) | 49, 0.080, 0.989 | 49, 0.080, 0.989 |
| Word processing (151) | 150, 0.083, 0.981 | 150, **0.079**, 0.981 |
| Painting (1) | 1, 0.000, 1.000 | unchanged |

64 documents changed: 61 better, none worse by the bar (layout +0.02 or words −0.01); three
drawings rose by at most 0.003 (`Crayons` 0.100 → 0.103, `Paper and Pencil 1`, `Calculator
Slide`). Private 800 (all word processing): our PDFs are byte for byte the same as before
(`CWK_NOW` fixed), so their scores cannot move.

| Document | Layout | Words | Cause |
|---|---|---|---|
| `Dark Side` | 0.255 → 0.050 | 0.921 → 1.000 | its document header was not printed, so records started 12 points high and pages held 50, not 49 |
| `Family and Friends List` | 0.593 → 0.199 | 0.000 → 1.000 | its notes layout is a PICT of text: now drawn as text, the picture's shapes decoded |
| `Making a Presentation` | 0.106 → 0.054 | 0.982 → 0.983 | styled values print at their own runs' size (30 and 16 points in 24-point fields) |
| 18 stationery introductions | about 0.048 → 0.027 | 1.000 | tool icons (paint frames) at one pixel a point, not scaled down |
| `Collection` | 0.170 → 0.150 | 1.000 | the icons; its title is still cut at y 31 by the replaced print record |
| `Sales Report`, `Names and Addresses`, `Asset Management` | −0.005 | – | footers at the bottom margin |
| 12 word-processing letterheads (`Business`, `Personal`, `School` stationery) | 0.14–0.29 → 0.03–0.28 | – | paint frames |
| `Lab Report` (WP), `Lease vs Purchase` (sheet) | 0.157 → 0.120, 0.333 → 0.260 | 0.755 → 0.865, 0.938 → 0.979 | pictures of text |
| 22 drawings | −0.001 to −0.041 | – | paint frames |

What ADR 0063 put down to the printer was mostly the header: AppleWorks starts `Dark Side`'s
records below its one-line header (12 points), not at the imageable area. What does depend on
the printer: the emulator's LaserWriter 8 replaces every print record another driver wrote by
its defaults (Letter, imageable area 30, 31 – 582, 761; 109 of 109 public records whose
values differ), which cuts `Dark Side`'s header and `Collection`'s title at y 31 and puts
`差込データ` on Letter. We keep the file's record (`docs/format/page-setup.md`, "Records from
other drivers"). `差込データ` stays at 0.741: AppleWorks printed its Shift-JIS text as Mac
Roman in Helvetica (no Japanese fonts in the emulator), and our page lacks the Japanese glyphs
(no bundled CJK font); the label and value positions match.

Left on databases (page-weighted gap 22.1 → 20.1): `Medical CW2DBase` (0.039 a page over 361
pages, 70 % of it: small font differences, same positions), `Clients Horizons d'Aventures`
(0.048 × 20), `差込データ`, `Collection`'s title and justified Times line breaks (word-processing
metrics, ADR 0040), `Family and Friends List`'s rounded frames (the raster decoder draws
their straight edges as several lines; AppleWorks fills the shadow blue).

## Drawings

Public drawings, 95 documents, before this work (main b2ce4e2, same measurement): same page
count 68, 119 pages scored, mean layout 0.158, words 0.911.

| Cause (base) | Documents | Pages / words |
| page count: AppleWorks prints the whole `DocInfo` grid, we stopped at the last object (slide and style templates 1 × 4 whose pages 2–4 show only the master page) | 23 | 65 pages missing |
| page count: second page across not laid out (`Newsletter 3`, 2 × 1) | 1 | 1 page |
| page count: we printed more (crop marks a few points past the edge; group bounds) | 3 | 3 pages |
| page size: a print record of another driver (A4-like 594 × 840) printed on Letter | 1 | 1 page |
| layout: frame fills and borders not drawn (blue bars, boxed labels, framed text) | 21 changed | the largest layout gains below |
| layout: hairlines (8.8 fixed-point width `00 04`, read as 0) not drawn | 45 docs with lines | form lines, tables |
| layout: header and footer in the margins instead of their master-page frames | 2 | `Function Lesson` 0.76 → 0.07 |
| layout: rotated frames drawn upright | 13 | 30 frames |
| layout: linked-text overflow printed on a new page over the canvas | 1 | `Newsletter 1` |
| still open: embedded spreadsheet frames not drawn | 6 | 11 frames (`Business Plan`, `Annual Report`, `Car For Sale Sign`; drawn since ADR 0045) |
| still open: printed dates (AppleWorks's print day, `12/29/26`) | 24 | one word per slide page |
| still open: charts (2), rotated pictures (2), page numbers starting at 0 (`Business Plan`), text metrics in linked newsletter columns | — | — (pictures turn and charts print their frame and title since ADR 0045) |

Each change, measured on all 95 drawings (`compare.sh` re-render, no reprint; 185 pages
from the grid change on):

| Render | Same page count | Mean layout | Words |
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

## Embedded frames, charts, page edges and turned pictures (ADR 0045)

Public, 341 documents, against the goldens' AppleWorks words as rebuilt by the current
`words.py` (base: main 485d84e, scored the same day). Layout is the mean over scored pages;
the word scores of the first step's run (mirrored before the goldens' words were rebuilt)
are left out.

| Render | Drawings: same pages, layout, words | Word processing | Spreadsheets | Databases |
|---|---|---|---|---|
| main 485d84e | 95, 0.083, 0.963 | 148, 0.139, 0.973 | 49, 0.211, 0.822 | 8, 0.691, 0.259 |
| + spreadsheet frames (cells, fill before, border after; continued frames) | 95, 0.075, — | 148, 0.137, — | 49, 0.211, — | unchanged |
| + turned and mirrored pictures, SVG text-frame turns | 95, 0.074, 0.980 | 148, 0.137, 0.976 | 49, 0.211, 0.822 | unchanged |
| + chart frame and title, drawing pages cut to their cell, objects over an edge on both pages | 95, 0.063, 0.980 | 148, 0.136, 0.976 | 49, 0.210, 0.823 | 8, 0.691, 0.259 |

Largest per-document gains (layout, words): `Car For Sale Sign` 0.657 → 0.042, 0.200 → 1.000;
`Lab Report` 0.575 → 0.240, 0.315 → 0.638; `Annual Report` 0.456 → 0.227; `Olympic Project`
0.702 → 0.498, 0.411 → 0.687; `Press Release` 0.370 → 0.195; `Business Plan` 0.112 → 0.061,
0.690 → 0.909; `Job Application` 0.182 → 0.088, 0.602 → 0.841; slide templates whose
background runs past the text area 0.07–0.20 → 0.01–0.03 (page clip); `Garage Sale Sign`
0.143 → 0.047 and `One-Fold BW` 0.124 → 0.067 (pictures turned). Spreadsheet documents gain
from the chart frames and titles (`Mortgage Analyzer` 0.398 → 0.369, `Event Budget`,
`Investment Tracker`); their cells are unchanged. No document got worse on page count, layout
or words. Rejected: none.

Private set (800 word-processing documents, counts only): main 799 same page count, layout
0.076, words 0.980; this branch identical, no document changed (it holds no drawing,
spreadsheet frame, chart or turned picture that moves a score). After merging main
(databases in their layout, ADR 0044) the public databases score as main's (44 of 44,
layout 0.160, words 0.955) and the other kinds as above; all 341: same page count 337, layout
0.144, words 0.952.

What is left: chart plots (done since ADR 0051, "Chart plots" below); `Business Plan`
prints its pages numbered from 0 and no stored field for that was found (its `DocInfo`,
`DocHeader`, section records and page-number token were compared with documents numbered
from 1: `Function Lesson`, `Flash Card`, `Newsletter 3`).

## Chart plots (ADR 0051)

Public, 341 documents, base main c3ae2b6 and this branch scored the same day (`score.sh`, hard
links to the goldens, `--cpus=6`). Mean layout difference per scored page and words found in
order, by kind (same page count unchanged in every kind):

| Render | Drawings | Word processing | Spreadsheets | Databases | All 341 |
|---|---|---|---|---|---|
| main c3ae2b6 | 95, 0.063, 0.980 | 148, 0.136, 0.976 | 49, 0.210, 0.823 | 44, 0.160, 0.955 | 337, 0.144, 0.952 |
| + chart plots, labels, legends; objects past a print range left out | 95, 0.062, 0.980 | 148, 0.135, 0.977 | 49, 0.205, 0.827 | 44, 0.160, 0.955 | 337, 0.143, 0.953 |

Per chart document (layout, words; base → branch): `Memo 1` 0.467 → 0.068, 0.693 → 0.771;
`Mortgage Analyzer` 0.369 → 0.050, 0.950 → 0.966; `Lease vs Purchase` 0.566 → 0.322,
0.875 → 0.938; `Olympic Project` 0.498 → 0.339, 0.687 → 0.867; `Event Budget` 0.792 → 0.744,
0.528 → 0.867; `Lab Report` 0.240 → 0.195, 0.638 → 0.752; `Newsletter 2` 0.203 → 0.143;
`Annual Report` 0.227 → 0.185; `Investment Tracker` 0.159 → 0.124, 0.955 → 0.985;
`Function Lesson` 0.091 → 0.080, 0.928 → 0.971; `Home Budget` 0.294 → 0.293 (its pies do
not print). No document got worse on page count, layout or words (threshold 0.005).
`cargo run -p differential` unchanged (text 298/346, pictures 143/0/22, tables 90/92,
pages 341/345).

How it was found: each chart's page, AppleWorks above ours, cropped and compared by eye; the
goldens' word positions (`page-NNN.words.tsv`) give the labels' exact baselines and fonts
(`Annual Report`: value labels 18 points apart, Helvetica 12, right-aligned at 272; title
baseline 25 points under the chart's top). The word score also counts order: AppleWorks prints
the value labels top down, then the axis titles, then the category labels, and we write them
in that order. Rejected along the way: the first reading of the block (1,260-byte header; its
"records" were shifted by two, so colours came from the wrong series); a fixed 4-point 3D
depth (too shallow for `Lease vs Purchase`); bars whose fronts sit on the value line (their
backs do); a shadow on every 3D chart's boxes (only bit 15 at 820 says so); drawing objects
right of a saved print range (`Home Budget`).

What is left: pictogram pictures (drawn as bars), bold/italic of chart texts, data labels,
the exact 3D depth and pie tilt, other gallery codes. Remaining word misses on chart pages were
not all traced; one known source is `Memo 1`'s legend, whose white names AppleWorks prints
invisibly (we print them white too, but where they fall in reading order may differ).

## Character styles, record pictures, section headers, AppleWorks 6 tables (ADR 0052)

Scored before (`2c6780b`) and after (this branch) on both sets; per kind: documents, same page
count, mean layout distance, mean word similarity.

| Set | Before | After |
|---|---|---|
| public word processing (151) | 148, 0.136, 0.976 | 148, 0.131, 0.978 |
| public drawings (95) | 95, 0.063, 0.980 | unchanged |
| public spreadsheets (50) | 49, 0.210, 0.823 | unchanged |
| public databases (44) | 44, 0.160, 0.955 | unchanged |
| private (800, word processing) | 799, 0.076, 0.980 | 799, 0.074, 0.987 |

Public: 14 documents better, none worse (page count, layout +0.002, words −0.0005). All the
gain is the headers and footers: 24 public documents name their header or footer only through
their section, and printed none; the header and footer now also print where AppleWorks puts
them (`Homework To Do List` 0.271 → 0.137 and words 0.910 → 1.000; `Letterhead 2` 0.260 →
0.087; `Research Paper Presentation` 0.667 → 0.083; `Parent Letter` 0.231 → 0.078). Record pictures do not move a score: both public
files print an introduction layout without the picture field. Character styles change no
printed run (runs print their own values), and no public or private document has a dingbat
font or an AppleWorks 6 table.

Private: 197 documents better, 3 worse by layout 0.002–0.006 while their words improve (0.962 →
0.984, 0.967 → 0.990, 0.968 unchanged); a header or footer that now prints adds words whose
lines AppleWorks breaks slightly differently. 566 of the 1,367 private documents name header
or footer zones in their sections and 511 have a title page.

AppleWorks 6 tables, against AppleWorks's own prints of the synthetic documents (1 × 1 and
2 × 3, printed with `print_docs.sh`): same position and size, the borders on the cell edges, the
text in cell A1.


## Chain overflow and linkable frames (ADR 0069)

Main ef535dc re-scored first (public word processing 150 of 151 / 0.079 / 0.981, drawings 95
/ 0.052 / 0.982, spreadsheets 49 of 50 / 0.080 / 0.990, databases 44 / 0.041 / 0.996,
painting 1 / 0.000 / 1.000; private 799 / 0.058 / 0.988). The branch renders every one of the
341 public and 800 private documents byte-identically to main, so all changes below are the
measurement (`aw_words.print_area`), re-scored on main's renders:

| Set | Before (old count) | After (new count) |
|---|---|---|
| public word processing (151) | 150, 0.079, 0.981 | unchanged |
| public drawings (95) | 95, 0.052, 0.982 | 95, 0.052, 0.985 |
| public spreadsheets (50) | 49, 0.080, 0.990 | unchanged |
| public databases (44) | 44, 0.041, 0.996 | unchanged |
| private (800, word processing) | 799, 0.058, 0.988 | unchanged (0.988) |

Documents whose words moved: public f0187 `Newsletter 1` 0.559 → 0.803 (its chain overflow,
drawn under the frames' clips down to y 2,739, no longer counted below the page) and f0142
`Investment Tracker` 0.989 → 1.000 (a landscape sheet's words past the paper); private f0406
and f0533 0.984 → 0.994. Layout unchanged everywhere. The `alice_10%` copies (f0018, f0286)
are no longer taken as scaled, but their 6120 × 7920 point pages are too large to score.

Still counted though not printed: overflow lines inside the page under their frame's clip.
Tracking `gS` / `rC` / `gR` through f0187's PostScript, page 1 draws 612 words on visible lines
and 894 on clipped ones (page 2: 587 and 256); the new count keeps 738 and 655. Synthetic
word-processing text boxes (`wb_*`, AppleWorks 6 prints): layout 0.097 → 0.083, 0.045 → 0.029,
0.045 → 0.028 with a wrap object in front, 0.021 both for the no-wrap control.

## Line breaks, page numbering and clipped words (ADR 0074)

Main fb9c3ad re-scored first (public word processing 150 of 151 / 0.042 / 0.981, drawings 95 /
0.052 / 0.985, spreadsheets 50 / 0.049 / 0.993, databases 44 / 0.041 / 0.996; private 799 /
0.055 / 0.988, lines within half a point 93.5 %, jumps one line more / less 253 / 158).

**Measurement first.** `ps_clips.py` follows each page's clips (`gS`/`rC`/`gR`, the saves of
images and embedded PostScript, image data skipped) and gives every `words.tsv` row the clip
of the `x y :M` its line was drawn from; a word counts when its middle is inside. Main's
renders under the new count: public drawings words 0.985 → 0.986, spreadsheets 0.993 →
0.997, word processing, databases and painting unchanged; 25 public documents move, none down
by 0.01 (`Newsletter 1` 0.803 → 0.889, its page 1 keeps 610 of 1,504 listed words); private
f0406 and f0533 0.994 → 0.998, mean unchanged.

**Renderer** (same count both sides):

| Set | fb9c3ad | ADR 0074 |
|---|---|---|
| public word processing (151) | 150, 0.042, 0.981 | 151, 0.039, 0.982 |
| public drawings (95) | 95, 0.052, 0.986 | 95, 0.051, 0.986 |
| public spreadsheets, databases, painting | 50 / 0.049 / 0.997, 44 / 0.041 / 0.996, 1 / 0 / 1 | unchanged |
| private (800) | 799, 0.055, 0.988 | 799, 0.053, 0.989 |
| private lines within half a point; jumps one line more / less | 93.5 %; 253 / 158 | 95.0 %; 116 / 66 |
| public lines within half a point | 75.8 % | 76.1 % |

Public 13 documents better, none worse (threshold layout 0.02, words 0.01); private 14 better,
none worse. Causes, ranked by differing breaks (`line_breaks.py`): tabs left of a hanging
indent (private f0456 and f0532 alone 156 of 378), stale ClarisWorks 5 columns whose line
count matched but height did not (`About the AppleScripts`, web-page and slide stationery),
fonts the Mac lacks in ClarisWorks 1–3 files (`DANSE.CWK`: 2 → 3 pages, words 0.740 →
1.000), the start page number (`Business Plan` `Page 0`), and the Insert Table cell zones
placed a second time. Not rules: `Rain Forest Project` (landscape, printed portrait by the
emulator's LaserWriter), the Arial Narrow documents.

## Sheets, databases and AppleWorks 6 tables (ADR 0075)

Main `fb9c3ad` re-scored first on the public spreadsheets and databases (score dirs with hard
links to the goldens, `compare.sh --cpus 6`), then the branch; the other public documents and
the 800 private ones rendered with both binaries (`CWK_NOW` fixed) and the ones whose PDF
changed scored with both.

| Set | Before: same pages, layout, words | After |
|---|---|---|
| Spreadsheet (50) | 50, 0.049, 0.993 | 50, **0.047**, 0.993 |
| Database (44) | 44, 0.041, 0.996 | 44, **0.036**, 0.996 |
| Word processing whose PDF changed (16) | 16, 0.164, 0.901 | 16, **0.149**, 0.901 |
| Drawings whose PDF changed (6) | 6, 0.054, 0.934 | 6, **0.047**, 0.935 |
| Private printed whose PDF changed (39 of 800; 93 of 1,368 files) | 39, 0.083, 0.990 | 39, **0.064**, 0.991 |

Page-weighted layout gap: spreadsheets 12.2 → 11.6, databases 20.1 → 17.5 (`Medical CW2DBase`
14.1 → 11.5: all 10,731 matched lines now on AppleWorks's baseline and line start). Public
better by the bar: `Resumé 2` 0.186 → 0.034 (the ADR 0070 "11 points low" lines were its
hanging-indent tabs), `Disaster Recovery Plan` 0.157 → 0.033, `Fax Cover Sheet 3`, `Parent
Letter`, `Resumé 1`, `Brochure`, `ESL Project`, `Gradebook`; none worse. Private: 13 better,
none worse; 761 printed documents byte-identical.

Method notes: the database rule came from the PostScript's `rF` rectangles against the
layout's bounds with a free offset per document (`rectrule.py` in the branch kit: floor,
round and ceil scored); landscape prints have txtwrite rows without positions along the line,
so `line_offsets.py` cannot place their lines: compare such pages by eye with both rotations
tried. The scorer's floor: an AppleWorks page against itself shifted one pixel scores
0.022–0.035, so the remaining 0.03–0.05 a page is under half a point.

## Drawn objects on whole points (ADR 0077)

Graphics-only ranking: each public page's darkness on a 2-point grid, AppleWorks's words (grown
by 6 points) masked, so text flow does not hide shape differences; the worst pages then read
side by side and in AppleWorks's PostScript (`x y w h rS` frames, `@c` / `@a` line hulls, image
matrices of patterns). Stroked rectangles matched between the two prints of the public drawings:
838 of 840 more than 0.2 points apart in 47 documents before, from fractional bounds AppleWorks
truncates. Synthetic documents (`draw_style_specs.py`: `ds_frac_*`, `ds_lines`, `ds_pat_phase`,
`ds_box_*`) proved each rule; ADR 0077 lists the PostScript they printed.

Public documents re-rendered (`compare.sh` on the 218 whose PDF changed; 32 × 32 layout map):

| Kind (changed docs) | Layout before → after | Words | Same pages |
|---|---|---|---|
| Drawing (91) | 0.0595 → 0.0541 | 0.9797 → 0.9797 | 91 → 91 |
| Database (31) | 0.0437 → 0.0424 | 0.9966 → 0.9966 | 31 → 31 |
| Spreadsheet (50) | 0.0773 → 0.0786 | 0.9826 → 0.9826 | 50 → 50 |
| Word processing (46) | 0.1141 → 0.1126 | 0.8300 → 0.8300 | 45 → 45 |
| Private word processing (599 of 800) | 0.0569 → 0.0544 | 0.9822 → 0.9822 | 598 → 598 |

Better by the threshold (8): the slide styles `B&WStyle1`–`3` (0.050 → 0.027, 0.034 → 0.014,
0.037 → 0.014: the master page no longer drawn twice), `Business Card 2` (0.109 → 0.078),
`Certificate 6` (0.058 → 0.034), `Envelope 2` (0.115 → 0.033), `Notebook` (0.051 → 0.029),
`Paper and Pencil 2` (0.157 → 0.105); worse: one,
`Income Statement` (+0.021), whose frames now sit where its PostScript draws them: a half-point
move across a cell boundary of the coarse map of a scaled landscape page.
