# Text measure: how AppleWorks positions lines and glyphs

How AppleWorks 6 places text on a printed page, measured on its own prints in the emulator
(ADR 0031, `docs/learnings/print-comparison.md`) and what the renderer follows (ADR 0023,
ADR 0040). Private numbers are counts only, computed on the emulator host.

## Method

- `tools/emulator/line_offsets.py` (PyMuPDF): AppleWorks's words (`page-NNN.words.tsv`, from
  txtwrite, whole-point coordinates) grouped into lines (one baseline), matched in drawing
  order with our words (each glyph's origin in `ours.pdf`); one record per line: AppleWorks's
  and our baseline, the first word's left edge, the last word's right edge, font and size.
  Only pages of the same size are used.
- `tools/emulator/line_stats.py`: offsets bucketed; the line advance error (our baseline step
  minus AppleWorks's between two consecutive lines of one page, both matched) by font and size.
- `tools/emulator/run_widths.py` (fontTools): run widths from the PostScript. LaserWriter 8 draws each AppleWorks run as `a (text) A` (`ashow`: the printer
  font's widths plus `a` per character) or `w a (text) J` (`awidthshow`, justified); `S` is a
  plain `show`. The extra `a` stretches the printer font to the width QuickDraw laid the run
  out with, so that width is `sum(linear widths) + n × a` (linear widths of the metric-compatible
  Liberation face).

## Vertical: line advance

The line advance (ADR 0023: QuickDraw's whole-point ascent + descent + leading of the tallest
run) matches AppleWorks for 96 % of consecutive line pairs on the private set (97,742 pairs,
800 documents) and 98 % public (15,856). Examples: Times New Roman 12 advances 15, 11 → 12,
10 → 11; Arial 9 → 10, 10 → 11; Times 12 → 12. The first line of a page sits on AppleWorks's
baseline for 96.5 % of the private pages. Lines within half a point of AppleWorks's baseline:
73.5 % before ADR 0040, 79.9 % after (6 points or more off: 18.8 % → 11.6 %, almost all whole
lines after a line broke at another word).

Remaining vertical differences, private set before and after ADR 0040 (jumps of the offset
between two consecutive matched lines, `line_stats.py --jumps`):

| Jump | Before → after | Cause |
|---|---|---|
| one line more or less | 2,230 → 1,372 | a line broke at another word (widths, below) |
| half a line | 1,590 → 1,168 | measurement: one AppleWorks line whose words are on two of our lines |
| 1 pt less | 1,114 → 1,152 | one AppleWorks line is a point taller (Times New Roman 12: 16 instead of 15; Arial 9: 11 instead of 10); not explained yet (lines with non-ASCII characters are twice as common among them) |

## Horizontal: glyph advances are whole points

QuickDraw lays text out with fractional widths off (AppleWorks's default): each glyph advances
by a whole number of points at the font's size. Run widths on 200 sampled private prints
(19,869 runs of 4 to 100 characters) against three models:

| Model | Mean abs. error per run, private | Runs within 0.6 pt | Public word processing (47,095 runs) |
|---|---|---|---|
| linear widths (unrounded) | 2.37 pt | – | 7.57 pt |
| each glyph rounded, halves up | 1.50 pt | 63 % | 2.75 pt (15 %) |

By font and size (private sample): Arial 6 to 10 pt and Times New Roman 8 to 10 pt match the
rounded widths for 95 to 100 % of their runs (Arial 9: 96.8 %, Arial 10: 99.4 %, Times New
Roman 10: 94.9 %). From 11 pt on the Mac's hinted widths differ from the rounded outline width
by a point for some glyphs (Times New Roman 12: 25 % of runs exact; `t`, `p`, `y` wider,
`g`, `x`, `V` narrower), which only Apple's or Microsoft's own fonts could give. Classic
families: Times 12 (public) 2.62 pt off rounded against 7.88 unrounded; Helvetica 12 is closer
unrounded (11.0 against 15.2: its bitmap widths are not Arial's). At 36 pt and more the classic
families print exactly the linear widths (no bitmap strike).

The renderer rounds every glyph advance (`fonts::whole_point_advance`) for line breaking,
tabs and alignment, and draws each run spread to that width (each glyph keeps its outline
width plus an equal share of the difference, as `ashow` does).

## Pages

AppleWorks prints the pages its own layout has (`DocInfo` page grid, `page-setup.md`); shapes
anchored below the last page are not printed (2 private documents whose graphics reach one
and two pages further printed 2 and 4 pages). The renderer drops trailing pages past the
stored count that hold no text (`build/trailing_pages.rs`).

## Date fields

Covered in `text-tokens.md`: AppleWorks prints the moment of printing, `m/d/yy` by default.
