# 0040. Text laid out as AppleWorks prints it: whole-point glyph advances, no textless pages past the stored count, print-time dates

Status: accepted (2026-12-30)

## Context

AppleWorks's own prints (ADR 0031) give the position of every word it printed. Measured per
line (`tools/emulator/line_offsets.py`, `line_stats.py`; `docs/format/text-measure.md`) on the
private set (800 documents, 123,606 matched lines) with main b2ce4e2:

- The line advance (ADR 0023) is right for 96 % of consecutive line pairs; the first line of a
  page is on AppleWorks's baseline for 96.5 % of the pages.
- But 18.8 % of the lines were 6 points or more off vertically and 13.4 % started with another
  word: lines broke at other words, and each changed break moves the rest of the page by a
  line (2,230 whole-line jumps). Line breaks follow the run widths.
- AppleWorks's PostScript shows the widths it laid runs out with (LaserWriter `ashow`
  spacing, `run_widths.py`): each glyph advances by its width rounded to a whole point
  (QuickDraw, fractional widths off). Rounded Liberation widths are within 0.6 pt for 63 % of
  19,869 sampled private runs and for 95 to 100 % of the Arial 6–10 pt and Times New Roman
  8–10 pt runs; the unrounded widths we used are off by 2.37 pt per run on average (rounded
  1.50; public 7.57 against 2.75).
- 3 private documents print another page count than ours: two have page-anchored shapes one
  or two pages below the page count AppleWorks stored (it printed the stored count, we added
  pages with only those shapes); one runs a few words into a second frame.
- Date fields: AppleWorks prints the moment of printing (the PostScript's
  `%%CreationDate`), `m/d/yy` in 56 of 79 private and 31 of 47 public documents with a date
  field (`Month d, yyyy` in most others; that setting is not decoded). We wrote `d-m-yyyy`
  (ADR 0024), and the comparison rendered ours at another moment, so every printed date
  was a miss.

## Decision

1. **Whole-point advances.** `FontSet::advance` rounds each glyph's width at its size to a
   whole point, halves up (`fonts::whole_point_advance`; widths under a point kept), for every
   font. Line breaking, tabs, alignment and justification use it; the PDF writer spreads each
   segment's glyphs to the laid-out width (outline width plus an equal share), as `ashow`
   does. HTML and SVG place segments at the same positions.
2. **No textless pages past the stored count.** In a word-processing document whose `DocInfo`
   stores a page grid, trailing pages after that count that hold no text are dropped
   (`build/trailing_pages.rs`); pages with text always stay.
3. **Dates as AppleWorks prints them on a US system:** `m/d/yy` (amends ADR 0024's format;
   the moment is still the conversion time).
4. **Measurement:** `compare.sh` renders ours at the print moment (`print_time.py`:
   `CWK_NOW` from `%%CreationDate`), so a printed date is an expected match, not a miss.
   `word_misses.py` counts a word as "split differently" only when it starts or ends a longer
   word of ours (two characters or more) or joins two of ours; a word found only inside
   another (`a` in `data`, glyph fragments of decorative fonts) gets its own cause.

## Options not taken

| | why not |
|---|---|
| Hinted widths of the real Times New Roman and Arial (11 pt and up differ from rounded by a point for some glyphs) | needs Microsoft's or Apple's fonts or a width table taken from them; not freely licensed (ADR 0029) |
| FreeType hinting of the Liberation faces | gives the rounded widths except at 9 and 10 pt, where it matched no better |
| Rounding only up to 10 pt, or not for classic families (Helvetica 12 is closer unrounded) | per-font tuning on mixed evidence; the measured sets improved with rounding everywhere |
| Lines of a saved column overflowing its bottom instead of moving on (DEAD-ENDS) | no measured change |

## Consequences

Print comparison (private 800 documents, public 341; same page count, mean layout
difference, words found in order):

| Step | Private | Public word processing (151) | Public all |
|---|---|---|---|
| main b2ce4e2 | 797, 0.087, 0.978 | 148, 0.150, 0.973 | 260, 0.271, 0.792 |
| whole-point advances | 797, 0.076, 0.980 | 148, 0.139, 0.973 | 260, 0.264, 0.792 |
| + textless pages dropped, dates, print-moment measurement | 799, 0.076, 0.980 | 148, 0.139, 0.973 | 260, 0.264, 0.793 |

Public drawings 0.916 → 0.928 words (stationery dates), spreadsheets and databases unchanged.
Private whole-line jumps 2,230 → 1,372; lines 6 points or more off 18.8 % → 11.6 %, lines
starting with AppleWorks's first word 85.0 % → 89.1 %. The differential (libmwaw) is unchanged.

- Glyphs inside a run are spaced slightly unevenly against their outline widths (at most half
  a point per glyph), as on AppleWorks's own prints.
- Times New Roman and Arial from 11 pt still break some lines elsewhere (the hinted widths).
- A shape placed below a document's last stored page is not drawn, as AppleWorks does not
  print it.
