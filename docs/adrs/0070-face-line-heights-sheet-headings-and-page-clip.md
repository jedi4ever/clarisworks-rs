# 0070. Face line heights, sheet heading labels, page clip and sheet pictograms as AppleWorks prints them

Status: accepted (2026-12-31)

## Context

At `main` `ef535dc` the public word-processing documents matched AppleWorks 6's own print at
150 of 151 page counts, mean layout difference 0.079 and 0.981 of its words found in order;
spreadsheets 49 of 50, 0.080, 0.990; the 800 private AppleWorks 6 word-processing documents
799 of 800, 0.058, 0.988, with 90.1 % of lines within half a point of AppleWorks's baseline.
Ranked by contribution (pages × layout difference, pages × missing words;
`docs/learnings/print-comparison.md`) the causes that span several documents were: the
private lines one point off (764 "1 pt less", 267 "1 pt more" between consecutive lines,
`line_stats.py`), the spreadsheets' heading cells (every sheet that prints its headings),
the teacurran `alice_*` family (twelve documents, zero margins) and one spreadsheet with a
page too many (`Lease vs Purchase`).

## Evidence

| Cause | What AppleWorks prints | What we printed |
|---|---|---|
| Underline, outline, shadow | a line one point deeper for an underlined run, one for outline, two for shadow, added up; one point taller for outline or shadow (87 synthetic documents: seven families, 9–24 points, the faces alone and together; `tools/emulator/underline_specs.py`, `underline_lines.py`) | plain line heights: 438 of the private "1 pt less" jumps follow an underlined line |
| Sheet heading cells | the corner and both bands as raised buttons drawn line by line (`docs/format/tables.md`); labels centred in whole-point Geneva widths rounding down, baseline 4 above the cell's bottom, numbers spread to that width (`3.589(10)A`; 5,577 row and 1,030 column labels in the public prints, every one fits) | labels centred with Helvetica-Bold widths, bevels a point off, no outer black edges |
| Page clip | every page cut to the print record's page rectangle (first `rC` after `%%EndPageSetup`); `alice_N%`, `alice_landscape` store zero margins and print every line's first 18–20 points cut off | the whole line |
| Sheet pictograms | `Lease vs Purchase`: one page; its three 18 × 32 pictures (after its chart's record, placed by no object) are not printed | a second page with the three pictures |

Two private documents (f1232, f1233) are set in Arial Narrow, which the emulator does not
have: AppleWorks printed them in Helvetica with Helvetica's line heights, 102 of the "1 pt
less" jumps. Not a rule of the format; left as they are.

## Decision

- `layout::run_measure::face_extra`: an underlined, outlined or shadowed run makes its line
  deeper and taller by the points above. A spreadsheet cell keeps its one line whatever its
  face (`table_cell_text`: never dropped, cut by the cell's clip), as AppleWorks prints the
  underlined totals of `Balance Sheet` inside their stored rows.
- `build/table_headings.rs` draws the headings as AppleWorks's PostScript does;
  `build/heading_labels.rs` places the labels by AppleWorks's widths. LaserWriter's spread
  of multi-digit row numbers is not copied: spread digits read back as `1 0` from a PDF (the
  scorer and any text extraction), so the digits keep their own advance, centred on the span.
- `build/print_clip.rs`: a word-processing page is cut to the printer's imageable area when
  its stored margins reach outside it (otherwise nothing could cross it).
- A printed spreadsheet does not flow pictures no object places after its cells
  (`reading_order_for_pages`): they are chart pictograms.

## Consequences

Numbers before and after are in `docs/learnings/print-comparison.md` (ADR 0070 section).
What is left: AppleWorks's justified Times lines in the stationery introductions break where
our widths do not (fractional widths); `alice_10%` (AppleWorks prints its 10 % sheet
unscaled); the Timesheet's landscape stationery printed portrait (ADR 0039); the private
documents in fonts the emulator lacks.
