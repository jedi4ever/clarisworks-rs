# 0074. Hanging-indent tab stops, re-flowed stale columns, missing fonts, page numbering and table cell text as AppleWorks prints them; words a clip hides are not counted

Status: accepted (2026-12-31)

## Context

At `main` `fb9c3ad` (re-scored: public word processing 150 of 151 page counts, mean layout
0.042, words 0.981, 75.8 % of lines within half a point of AppleWorks's baseline; the 800
private AppleWorks 6 word-processing documents 799 of 800, 0.055, 0.988, 93.5 %, with 253
"one line more" and 158 "one line less" jumps, `line_stats.py --jumps`) the biggest
word-processing error class left was lines that break at another word than AppleWorks's,
which pushes every following line on the page by a whole line. Named leads: the justified
lines of the stationery introductions, `DANSE.CWK` (one page short), the `Business Plan`
page numbers, the AppleWorks 6 Insert Table file whose tables print over each other, and
ADR 0069's measurement lead (words AppleWorks draws under a frame's clip inside the page were
still counted).

## Evidence

`tools/emulator/line_breaks.py` (new) lists every line AppleWorks breaks at another word than
we do: it matches AppleWorks's words with ours in drawing order, counts only lines that start
where one of ours starts (so the lines one difference pushes along count once), and gives
each difference its direction (we break earlier or later), our width minus AppleWorks's over
the words the two lines share, and whether AppleWorks's line is justified, has a tab or ends
in a hyphen; `line_break_stats.py` counts them (numbers and font names only). On main's
renders: 378 differing breaks in 60 private documents (156 of them in two, f0456 and f0532)
and 235 in 39 public ones. Grouped by document and checked against structure (`cwk json`:
rulers, sections, stored columns, fonts) and, for public files, AppleWorks's page next to ours:

| Cause | What AppleWorks prints | What we printed | Documents |
|---|---|---|---|
| Tab left of a hanging indent | the text after the tab starts at the left indent (paragraphs indented 23, 37, 111 points with a first-line indent back to 0) | the next half-inch default stop: 13 to 75 points further right or left, so the line holds more or fewer words | private f0456, f0532 (156 of the 378 differing breaks), public `Disaster Recovery Plan` (explicit stops at 0, 72, … and an indent of 36: AppleWorks 36, we 72) |
| Stale saved columns with the same line count | ClarisWorks 5 saved `About the AppleScripts`'s first column as 42 lines in 620 points; AppleWorks 6 sets the same 42 lines in about 520 and fills the page with four more | the saved column starts (ADR 0061 checked line counts only, and skipped bodies with inline graphics) | public f0029 and five other ClarisWorks 5 files |
| Fonts the Mac lacks (ClarisWorks 1–3) | `DANSE.CWK` (ClarisWorks 1, from Windows; MS Sans Serif, Dauphin, Hancock, ShelleyAllegro BT): only Helvetica in the PostScript, at 1.04 × each size, and Geneva's line steps (14 points: 18); its lines wrap where Geneva's advances end | Liberation Serif/Sans widths and heights: 2 pages instead of 3 | public f0004 (and the two Japanese ClarisWorks 2 files, whose fonts the emulator lacks too) |
| Start page number | `Business Plan` prints `Page 0` … `Page 5`: Format > Document, "Start at page" 0, a u16 at offset 96 (generation 5; 100 in AppleWorks 6) | 1 … 6 | public f0055; private AppleWorks 6 files with another start |
| Table cell text zones | the cells' text inside their cells only | each table's cell text also at the text area's top-left corner (the zone holding the cells' text boxes has no father, so it was placed as a root): the second table's cells printed over the first | LibreOffice `writer__ClarisWorks_6.0.cwk` |

Not rules, left as they are: `Rain Forest Project` is a landscape page that the emulator's
LaserWriter printed portrait on Letter, cut at the right (the printer, ADR 0068); the private
Arial Narrow documents (ADR 0070); public databases' Geneva 9 fields (another builder).

## Decision

1. **A hanging indent is a tab stop** (`layout/tabs.rs`): left of the left indent, a tab goes
   to the indent unless an explicit stop comes first.
2. **Stale columns also by height** (`build/stale_columns.rs`): a file saved before
   AppleWorks 6 re-flows when a full saved column's used height is more than 6 points from our
   lines' height for its text (line counts as before), bodies with inline graphics included.
3. **Missing fonts lay out as Geneva in ClarisWorks 1–3 files** (`build/missing_font.rs`): a
   run whose font name a Mac OS 9 system with AppleWorks 6 does not have gets Geneva's line
   rule and Geneva's advances measured with the ADR 0046 generator, kept under their own name
   (`MacFont::MissingGeneva`, 28 entries in `measured.bin`) so Geneva's own runs keep the
   outline widths (ADR 0046). AppleWorks 6 files keep their fonts (AppleWorks substitutes
   those by name).
4. **Page numbers start at the stored start** (`style/page_numbering.rs`,
   `PageSetup::first_page_number`, `run_field.rs`): generations 5 and 6.
5. **Table cell zones are not page objects** (`layout/table_cells.rs`).
6. **Measure what shows** (`tools/emulator/ps_clips.py`, `aw_words.aw_page_words(visible)`):
   each `words.tsv` row gets the clip of the move its line was drawn from (`gS`/`rC`/`gR`
   tracked through the page, `:imsv`/`:j`, `psb`/`pse` and `bu`/`bn` too, image data skipped)
   and counts only when the middle of the word lies inside it. A page whose rows cannot be tied
   to the moves (fewer than half) and scaled prints keep the old count.

## Consequences

Scored with `compare.sh` against AppleWorks's prints (fb9c3ad re-scored first; the new word
count applied to both sides, see below):

| Set | fb9c3ad | This branch |
|---|---|---|
| public word processing (151) | 150 same pages, layout 0.042, words 0.981 | 151, 0.039, 0.982 |
| public drawings (95) | 95, 0.052, 0.986 | 95, 0.051, 0.986 |
| public spreadsheets (50) | 50, 0.049, 0.997 | unchanged |
| public databases (44), painting (1) | 44, 0.041, 0.996; 1, 0.000, 1.000 | unchanged |
| private word processing (800) | 799, 0.055, 0.988 | 799, 0.053, 0.989 |
| private lines within half a point | 93.5 % | 95.0 % |
| private jumps one line more / less | 253 / 158 | 116 / 66 |
| private differing breaks (`line_breaks.py`) | 378 in 60 documents | 107 in 46 |
| public lines within half a point | 75.8 % | 76.1 % |
| public differing breaks | 235 in 39 documents | 216 in 34 |

Per document (layout ±0.02 or words ±0.01): public 13 better, none worse (`DANSE.CWK` 0.358 →
0.061 and words 0.740 → 1.000 with its 3 pages; `About the AppleScripts` 0.335 → 0.027, words
0.867 → 0.999; `Disaster Recovery Plan` 0.157 → 0.033; f0231 0.186 → 0.034); below the
threshold two web-page templates moved the other way (f0210, f0215: layout +0.018, +0.019:
re-flowed, page 4 starts 10 points higher; their sibling f0213 got 0.021 better). Private 14
better, none worse (f0532 0.117 → 0.029, f0406/f0533 0.136 → 0.049, f0456 0.244 → 0.170).
The LibreOffice Insert Table file has no AppleWorks print; its two tables no longer overlap.
`cargo run -p differential` unchanged (text 320/362, pictures 152/0/26, tables 98/100, pages
352/356).

**Measurement (decision 6), main's renders re-scored with the new count:** public drawings
words 0.985 → 0.986, spreadsheets 0.993 → 0.997 (the copies of spilled cell text each count
where their cell shows them), word processing 0.981 and databases unchanged; 25 public
documents move, none down by 0.01 (`Newsletter 1` 0.803 → 0.889: page 1 keeps 610 of 1,504
listed words, ADR 0069 counted 612 visible by hand; f0256 0.613 → 1.000, f0212 0.962 → 0.991;
`Rain Forest Project` 0.853 → 0.846). Private: 2 documents (f0406, f0533 0.994 → 0.998), kind
mean 0.988 unchanged. A jump in a chart of words over time at this point is the measurement,
not the renderer.

What is left: the private Arial Narrow documents (f1232, f1233; the emulator lacks the font);
Times New Roman 8–10 and Arial 8–9 lines one point wider or narrower than AppleWorks's (84 of
the 107 private differing breaks are "earlier", half of them with equal widths: tab lines and
the right edge); f0069/f0234 (Arial 9) and f0178/f0177 (several lines: tables of tabs); the
justified lines of the stationery introductions break as AppleWorks's once their columns are
right (`About the AppleScripts`), the rest of `Rain Forest Project` is a landscape page the
emulator printed portrait; Geneva's measured advances apply to missing fonts only; the
generation 4 start-page offset and AppleWorks 6 sections that restart numbering are not
known; database page numbers (`db_items`) still count from 1.
