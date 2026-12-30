# 0057. Line spacing as AppleWorks prints it

Status: accepted (2026-12-30)

## Context

A ruler's line spacing is either proportional (single, 1.5, double, … stored in half lines
above single) or a fixed distance (`docs/format/styles.md`). The renderer multiplied the
line's natural height by the proportion (ADR 0023) and gave a fixed spacing the font's ascent
above the baseline. AppleWorks's prints disagreed: a paragraph at 1.5 lines of Arial 12 (single
line 14 pt) prints 19 pt apart where we used 21, and other public files at 1.5 and 2 lines were
off in both directions (`docs/format/text-measure.md`, open item since ADR 0046).

## Decision

1. **Measure the rule with synthetic documents.** AppleWorks 6's AppleScript dictionary
   exposes a paragraph's line spacing, space before and space after as measurement records
   (`«class pSpa»`, `pSpB`, `pSpA`: value and unit; found with
   `guest/probe-spacing.applescript` and `-2`). `tools/emulator/spacing_specs.py` writes one
   spec per font and size; `guest/spacing-documents.applescript` makes the document (fifteen
   paragraphs of synthetic words, about four lines each: every proportional spacing after a
   single-spaced paragraph, fixed points below and above the line height, a word twice the
   size in single, 1.5, double and fixed paragraphs) and the usual print loop prints it;
   `spacing_lines.py` reads each printed baseline and `spacing_fit.py` checks every step
   against the rule. Times, Helvetica, Arial, Geneva, Courier, Palatino and Times New Roman at
   9–12, 14, 18, 24, 36 and 48 pt, plus six space-before/after documents: 69 documents, 243
   pages, 3,618 steps, none off the rule.
2. **Proportional spacing adds whole points of the ascent below each line.** A line spaced
   `n` lines keeps its ascent and gets `floor((n − 1) × ascent)` more below its baseline, on
   every line of the paragraph including the last; `ascent` is the tallest run's (the same
   runs that set the natural height, ADR 0046). Arial 12 (ascent 11, line 14): 1.5 → 19,
   2 → 25, 2.5 → 30, 3 → 36. The ruler stores half lines, so 1.25 does not exist (AppleScript
   rounds it to single).
3. **Fixed spacing is exact.** A line spaced `P` points is `P` high whatever its fonts (7 pt
   under 12 pt text overlaps, a 24 pt word in a 24 pt line does not widen it), with
   `floor(0.75 × P)` above the baseline and the rest below.
4. **Every length unit stores points.** Line spacing in inches, points or picas is stored in
   points with the unit in the low three bits (1 inch, 2 points, 6 picas; 0.5 in = 36);
   unit 1 used to be rejected. Space before and after are stored in points too (a dialog value
   of one line is saved as 16 pt and prints 16 pt in 12 and 24 pt text); their unit byte only
   says how the dialog shows them, as the parser already assumed.

`layout::line_spacing::spaced_line` implements 2 and 3; `line_build` calls it for every line.

## Options not taken

| | why not |
|---|---|
| Patching the ruler bytes of an AppleWorks-made file to set the spacing | the dictionary sets it, so AppleWorks writes its own rulers and no format guess is involved |
| Spacing applied to ascent + descent, or to the font size | Arial 12 at 1.5 would be 21 or 20; every measured step fits the ascent alone |
| Rounding the extra to the nearest point | each proportional extra is a whole or half multiple of the ascent; every half (Arial 12 at 1.5: 5.5) prints cut down |

## Consequences

Print comparison, main bf3f96d → this ADR (same page count, mean layout difference, words
found in order; `docs/learnings/print-comparison.md`):

| Set | main bf3f96d | this ADR |
|---|---|---|
| private (800) | 799, 0.058, 0.987 | 799, 0.058, 0.987 |
| public word processing (151) | 148, 0.117, 0.979 | 148, 0.116, 0.979 |
| public drawings (95) | 95, 0.059, 0.981 | 95, 0.056, 0.982 |
| public spreadsheets (50) | 49, 0.204, 0.827 | 49, 0.204, 0.827 |
| public databases (44) | 44, 0.154, 0.956 | 44, 0.154, 0.956 |

Baselines within half a point of AppleWorks's: private 89.9 % → 90.0 % (125,512 lines; few
private documents space their lines: 4 changed, all better), public 55.7 % → 56.0 %, the 69
synthetic documents 20.7 % → 96.9 % (the rest: Geneva, and Palatino at 36 and 48, whose
metrics ADR 0046 does not ship). Public documents better / worse by any layout change: 21 / 2,
words unchanged; both worse ones step exactly as AppleWorks now and uncover other errors
(text wrapped around a spreadsheet frame, inline graphics' height), listed in
`docs/learnings/print-comparison.md`. The f0252 page that starts 24 pt low is not spacing (a
saved column shorter than the printed text area). `tests/line_spacing_print_test.rs` keeps
four of the synthetic documents and AppleWorks's 202 printed baselines as a fixture.
