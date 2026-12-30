# 0051. Charts drawn from their charted cells as AppleWorks prints them

Status: accepted (2026-12-30)

## Context

ADR 0045 printed a chart's frame and title; the plot was missing because the chart block was
not understood past the charted range and the boxes, and libmwaw skips it (`readChartData`:
"not implemented"), so there was nothing to compare with but AppleWorks itself. The public
corpus holds 13 charts in 11 documents (bar, stacked bar, pictogram, line, pie, X-Y scatter),
all printed by AppleWorks 6 in the emulator (`/tank/cwk/cwk-emu/goldens/public`), with
AppleWorks's own word positions for every label.

## Decision

- Read the first chart block as the ClarisWorks list it is (836-byte header, 206-byte
  records; the first reading's 1,260-byte "header" was the header plus two records): series
  orientation, legend, 3D and shadow flags, both axes (min, max, step, automatic-step and
  show-title flags, grid line style, title), the title part and one style record per series
  plus the legend's (`docs/format/charts.md`). Chart texts resolve their font through the
  style sheet as cells do.
- Take the values and labels from the charted range of the sheet, cached formula results
  included; the value labels use the first value cell's number format. Where the file stores
  no step, use the rule that reproduces every corpus print (powers of ten, tenths of a range
  under 1.5 powers, fifths of a typed-in scale).
- Draw the chart in `build/chart` as ordinary `RenderItem`s (shapes and text blocks), so the
  PDF, HTML and SVG writers draw the same chart (ADR 0049) and no writer has chart code.
- Pictograms are drawn as bars: the pictures they stack are not decoded. Unknown gallery
  codes keep the frame and title only.
- A sheet with a saved print range leaves out drawn objects right of the range, as
  AppleWorks did with `Home Budget`'s two pies.

Geometry that the file does not say (bar slot width, 3D depth, label gaps, legend spacing,
shadow offsets) is measured from the prints and named as constants with the document it was
measured on.

## Consequences

- All 11 chart documents score better on layout and most on words
  (`docs/learnings/print-comparison.md`, "Chart plots"); no public document got worse.
- The constants fit 13 charts of one AppleWorks version; charts with other gallery codes,
  data labels, log scales or AppleWorks 5 defaults may draw differently. Synthetic charts made
  in the emulator, one setting at a time, are the way to pin the rest down.
- Rejected: drawing the chart as a picture (libmwaw has none to offer, and a raster would
  differ per writer); guessing series colours from a fixed palette when the records are
  stored (the corpus shows stored colours, patterns and invisible white legend text).
