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
`g`, `x`, `V` narrower); ADR 0046 measures them (below). Classic
families: Times 12 (public) 2.62 pt off rounded against 7.88 unrounded; Helvetica 12 is closer
unrounded (11.0 against 15.2: its bitmap widths are not Arial's). At 36 pt and more the classic
families print exactly the linear widths (no bitmap strike).

Tabs: a tab in text left of the paragraph's left indent (a hanging first line) stops at the
indent unless an explicit stop comes first; past the indent the explicit stops, then every
half inch (`layout/tabs.rs`; `Gradebook`'s `1. Drag…` lists, `Resumé 2`, `Disaster
Recovery Plan`; ADR 0075).

The renderer rounds every glyph advance (`fonts::whole_point_advance`) for line breaking,
tabs and alignment, and draws each run spread to that width (each glyph keeps its outline
width plus an equal share of the difference, as `ashow` does).

## Measured Mac fonts (ADR 0046)

AppleWorks's own advances and line heights, read off its prints of synthetic documents
(`docs/learnings/emulator.md`, "Synthetic metrics documents"): per font, size and style a
document whose lines are `I`, the character repeated n times (20, fewer from 21 pt), `I`, for
every Mac Roman code 0x21–0xFF, plus a line of spaces and the `I` line itself. LaserWriter
draws each line as one run stretched to QuickDraw's width, so a line's printed width is the
sum of its whole-point advances: `adv(c) = (width - 2 adv(I)) / n`, with `adv(I)` from the `I`
line (txtwrite's whole-point glyph boxes: within 1/n point). The line height is the baseline
step, the ascent the first baseline below the 72 pt top margin. `glyph_advances.py` →
`metrics_table.py` → `fonts/mac_metrics/measured.bin`.

| Fonts | Sizes | Styles | Kept |
|---|---|---|---|
| Times New Roman, Arial, Times, Helvetica | 6–18, 20, 24, 36 | plain, bold, italic, bold italic | 256 of 256 |
| Palatino, Courier, Courier New, Geneva, New York, Georgia, Verdana, Trebuchet MS, Comic Sans MS | 9–14, 18, 24 | the same | 254 of 288 (Geneva's 28 not shipped, below) |

34 documents of the wide fonts (Comic Sans MS, Geneva, Georgia, New York and Verdana at 24;
Georgia bold, New York and Verdana at 18; Verdana bold at 13 and 14) wrapped a line (the
count was too high for their widest glyphs) and are left out; their runs keep the rounded Liberation widths. Geneva is measured but left out of the table:
its bitmap digits are a point wider than Liberation Sans's, so ours spreads them like
AppleWorks does, and `pdftotext` (our side of the word comparison) then splits `9/13/97` into
characters; public spreadsheets lost 0.004 words (0.822 → 0.818) for no line-break gain.
482 entries, 110 KB. Every printed line of every
document advanced by the same step: no character makes a line taller.

What the measurements show against the rounded Liberation widths (the renderer before ADR
0046), glyphs of 222 that differ:

| Font | Sizes where 0–4 differ | Sizes where many differ | Line height, ascent |
|---|---|---|---|
| Times New Roman | 6–10, 14, 18, 20, 36 | 11–13, 15–17, 24 (12: 24 plain, 68 bold; 13: 66; 17: 77) | as the rounded face metrics at every size and style |
| Arial | 6–10, 14, 18, 20, 36 | 11–13, 15–17, 24 (11: 69 plain, 52 bold) | as the rounded face metrics |
| Courier New | all | – | as the face |
| Times, Helvetica (classic) | 6, 8, 36 | the rest; bold at 7, 9, 10 (QuickDraw's bold of the bitmap: about +1 per glyph) differs for most | the `GetFontInfo` rule (ADR 0023) except Times 7 (9 = 7 + 2, rule 7) and Times 10 bold italic (11) |

For the TrueType fonts the rounded outline width is right at some sizes (the 0–4 column) and,
in between, the Mac's widths are a point wider or narrower for a tenth to a third of the
glyphs (consistent with per-size device widths in the fonts; not checked). Classic families printed with LaserWriter's own printer fonts
are spread from the driver's idea of the printer widths, so a few of their glyphs measure off
whole points (Times 12: about 8 per style); those are stored as unmeasured.

The paragraph mark: AppleWorks makes a paragraph's last line as tall as the style of the
return that ends it needs (a return in a larger size makes the last line taller). With
`Paragraph::mark_style` the private "1 pt less" jumps fell from 1,159 to 770 (main: 1,152;
with the table and the mark: 765).

Underline, outline and shadow (ADR 0070): AppleWorks makes a line deeper below its baseline
for an underlined run (1 point), an outlined one (1) and a shadowed one (2), added up when a
run has several (all three: 4), and a point taller above it for outline or shadow (1 in
all). Every font and size measured: 63 synthetic documents in Times New Roman, Arial,
Helvetica, Times, Geneva, Palatino and Courier at 9–14, 16, 18 and 24 points (whole
paragraphs and single words) and 24 with the faces together (`underline_specs.py`, the
inline-graphics job; `underline_lines.py` reads the steps). It is what most of the remaining
"1 pt less" jumps were: 438 of the 764 private ones followed a line that LaserWriter
underlines (`uNNN :p` before the run, the rule drawn as `w F`; private Times New Roman 12: 16
instead of 15), against 99 underlined lines with no jump. 102 more are two private
documents (f1232, f1233) in Arial Narrow, which the emulator does not have: AppleWorks
printed them in Helvetica with Helvetica's line height (not a rule of the format).

## Line spacing (ADR 0057)

Measured with synthetic documents AppleWorks made and printed (`docs/learnings/emulator.md`,
"Synthetic line-spacing documents"): seven families at 9–12, 14, 18, 24, 36 and 48 pt, each
with every proportional spacing, fixed points below and above the line height, a word twice
the size, and space before and after; 3,618 printed line steps, every one on the rule
(`tools/emulator/spacing_fit.py`):

- **Proportional, `n` lines** (stored in half lines, so 1, 1.5, 2, 2.5, 3, …; 1.25 does not
  exist): step = `h + floor((n − 1) × A)`, with `h` the natural line height (ascent + descent
  + leading of the tallest run) and `A` that run's ascent. The extra goes below every line,
  the paragraph's last included: the first line of a 1.5-spaced paragraph sits a single step
  below the line before it, and the line after the paragraph one spaced step below its last.
  A word of another size on the line counts with its own ascent (Arial 12 with an Arial 24
  word at 1.5 lines: 17 below that baseline instead of 6, the next line 28 lower).
- **Fixed, `P` points**: every line is exactly `P` high whatever its fonts (7 pt under 12 pt
  text overlaps; a 24 pt word in a 24 pt line does not widen it), `floor(0.75 × P)` of it
  above the baseline.
- **Units**: lengths in inches, points or picas are stored in points (0.5 in = 36, 2 pi = 24)
  with the unit in the low three bits; space before and after are points too (a dialog value
  of 1 line is saved and printed as 16 pt, in 12 and 24 pt text alike).

Single line height `h` / ascent `A` AppleWorks printed (Geneva's lines are about 4/3 of its
size, its ascent the size; Geneva and Palatino at 36 and 48 are in the table since ADR
0061, Geneva below 36 is not, ADR 0046):

| Font | 9 | 10 | 11 | 12 | 14 | 18 | 24 | 36 | 48 |
|---|---|---|---|---|---|---|---|---|---|
| Arial | 10/8 | 11/9 | 12/10 | 14/11 | 16/13 | 21/16 | 28/22 | 42/33 | 55/43 |
| Courier | 11/8 | 12/9 | 11/8 | 12/9 | 14/11 | 18/14 | 24/18 | 36/27 | 48/36 |
| Geneva | 12/10 | 13/10 | 15/11 | 16/12 | 18/14 | 24/18 | 32/24 | 48/36 | 64/48 |
| Helvetica | 11/8 | 12/9 | 11/8 | 12/9 | 14/11 | 18/14 | 24/18 | 36/28 | 48/37 |
| Palatino | 9/7 | 12/9 | 12/9 | 13/10 | 16/12 | 20/15 | 27/20 | 40/30 | 52/39 |
| Times New Roman | 10/8 | 11/9 | 12/10 | 15/11 | 16/12 | 21/16 | 27/21 | 42/32 | 55/43 |
| Times | 11/8 | 12/9 | 11/8 | 12/9 | 14/11 | 18/14 | 24/18 | 36/27 | 48/36 |

Example, Arial 12 (14/11): 1.5 lines → 19 (we multiplied: 21), 2 → 25, 2.5 → 30, 3 → 36;
Times 12 (12/9): 16, 21, 25, 30.

Our render of the 69 synthetic documents against AppleWorks's prints (`line_stats.py`):
baselines within half a point 20.7 % → 96.9 %, line advance equal 53.3 % → 97.2 %, first
line of a page 81.1 % → 100 %; the rest are Geneva and Palatino 36/48 (metrics, above).

Lone text boxes: AppleWorks saves each text box's line count with its column
(`stored_columns`); a box saved with one line per paragraph is laid out wide enough for its
lines, up to a tenth wider than the box (ADR 0046, decision 5), except a single word wider
than the box, which AppleWorks's print breaks inside the word.

Result on the private set (638 documents with pages of the same size, 124,555 lines; main
485d84e → ADR 0046):

| Measure | main | ADR 0046 |
|---|---|---|
| baseline within half a point of AppleWorks's | 79.9 % | 89.9 % |
| baseline 6 points or more off | 11.6 % | 4.5 % |
| first word at AppleWorks's line start (within half a point) | 67.5 % | 77.7 % |
| last word ends within half a point | 49.9 % | 64.8 % |
| line advance equal to AppleWorks's | 97.1 % | 98.9 % |
| first line of a page on AppleWorks's baseline | 96.5 % | 98.3 % |
| whole-line jumps (one line more / less) | 703 / 669 | 253 / 150 |
| "1 pt less" jumps | 1,152 | 765 |

## Pages

AppleWorks prints the pages its own layout has (`DocInfo` page grid, `page-setup.md`); shapes
anchored below the last page are not printed (2 private documents whose graphics reach one
and two pages further printed 2 and 4 pages). The renderer drops trailing pages past the
stored count that hold no text (`build/trailing_pages.rs`).

## Date fields

Covered in `text-tokens.md`: AppleWorks prints the moment of printing, `m/d/yy` by default.

## Raised, lowered and inline lines (ADR 0061)

- **Superscript and subscript** (face bits 0x100 / 0x200, drawn at full size, shifted
  `round(0.2 × size)`): the line grows by the shift plus 1 pt, above for superscript, below
  for subscript; an empty paragraph in that style too. Helvetica 9, 10, 14, 24, 36: 3, 3, 4,
  6, 8 pt (`tools/emulator/inline_specs.py`, "script" documents).
- **Inline graphics**: the line holds the zone from its origin to its stored size, grown by
  half the pen (whole points) where an object reaches past it; a 10 pt square with a 1 pt pen
  at (1, 1) in an 11 × 11 zone is 12 pt tall.

## Line breaks against AppleWorks's (ADR 0074)

`tools/emulator/line_breaks.py` lists every line AppleWorks breaks at another word than we do
(direction, width difference over the shared words, justified/tab/hyphen), counting only
lines that start where one of ours starts. Private set, main fb9c3ad → ADR 0074: 378
differing breaks in 60 documents → 107 in 46; public 235 in 39 → 216 in 34. What fixed them:

- **A hanging indent is a tab stop.** In a paragraph whose first line starts left of the left
  indent, a tab before the indent goes to the indent (private paragraphs indented 23, 37 and
  111 points; public `Disaster Recovery Plan` with explicit stops at 0, 72, … and an indent of
  36 goes to 36), unless an explicit stop comes first; default stops come after it.
- **Missing fonts are Geneva.** In ClarisWorks 1–3 files (fonts by Mac number), a font a Mac
  OS 9 system lacks lays out in Geneva, the application font: Geneva's line rule and its
  advances (`DANSE.CWK`: 14 points step 18, lines wrap where Geneva's wider glyphs end;
  LaserWriter prints Helvetica at 1.04 × the size).
- **Stale columns by height.** Saved columns of pre-AppleWorks 6 files are re-flowed when
  their used height is more than 6 points from our lines' (ClarisWorks 5's 42 lines in 620
  points are about 520 in AppleWorks 6, which fills the page with four more lines).

Lines within half a point of AppleWorks's baseline: private 93.5 % → 95.0 %, "one line
more/less" jumps 253/158 → 116/66; public 75.8 % → 76.1 %.
