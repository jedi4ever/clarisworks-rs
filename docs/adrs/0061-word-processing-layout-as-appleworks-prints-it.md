# 0061. Text wrap, inline graphics, stale columns and script lines as AppleWorks prints them

Status: accepted (2026-12-31)

## Context

The line-spacing work (ADR 0057) left four word-processing leads where our layout and
AppleWorks 6's print disagree: the public "Press Release" runs its body under a spreadsheet
frame AppleWorks wraps the text around, and its title sits 6 pt low; the public "Job
Application" counts its inline radio-button ovals 7 pt tall where AppleWorks steps 23 pt at
double spacing; the public "Telesales Script - Inbound" starts page 2 a paragraph early; Geneva
and Palatino at large sizes had no measured line metrics (ADR 0046).

## Decision

1. **Text wrap is stored per object and applies to the body too.** AppleWorks 6's own
   dictionary (`aete` of the application): `text wrap` (`pWrp`: `no wrap` `NoWr`, `regular
   wrap` `RgWr`, `irregular wrap` `IrWr`) and `wrap gutter` (`pGtr`, "the number of pixels to
   allow between an object and the text wrapping around it"). Setting the gutter to 5 and 12
   in `guest/wrap-documents.applescript` changes only byte 39 of the object record
   (ClarisWorks 5 on; `GraphicStyle::wrap_gutter`, `docs/format/graphics.md`); 292 of 295
   regular-wrap objects in public ClarisWorks 5 files store 5, the default used before.
2. **A line beside an object keeps both sides.** A line whose height meets an object's
   keep-out box is cut into the stretches left and right of it (`layout::wrap::free_stretches`),
   each filled in turn on the same baseline; the body flowing through frames
   (`build/line_flow.rs`) gets the wrap objects of its page as well, not only text boxes.
   The keep-out box is the bounds grown by the pen width, and sideways by the gutter too:
   "Press Release" puts a spreadsheet frame at x 125–441 with a 2 pt pen and a 5 pt gutter,
   AppleWorks stops the text before 118 and starts it again at 448; "Business Card 1" prints a
   line 3 pt under a label box at the margin, so the gutter does not count above and below.
   Irregular wrap is still approximated by the box (ADR 0023).
3. **An inline graphic is as tall as its zone, pen included.** `guest/inline-documents.applescript`
   pastes rectangles and ovals of 5–40 pt with pens 0, 1 and 3 into paragraphs at single, 1.5
   and double spacing (`inline_specs.py`): the line holds the zone from its origin to its
   stored size, grown by half the pen (whole points) where an object reaches past it; a 10 pt
   oval with a 1 pt pen at (1, 1) stands 12 pt. "Job Application"'s ovals at (2, 2)–(9, 9) in a
   10 × 10 zone count 10 pt (3 + 10 + 10 at double spacing).
4. **Saved column starts are dropped when they are stale.** AppleWorks lays the text out
   again when it prints; a ClarisWorks 5 file saved its first column with 50 lines where
   AppleWorks 6 (and our lines) break the same text into 49, so the print fits one more
   paragraph on the page. For a body of one column per page, one section and no inline
   graphics, in a file saved before AppleWorks 6, the saved starts (ADR 0029) are used only
   while every full saved column holds as many of our lines as it saved
   (`build/stale_columns.rs`); otherwise the body re-flows. AppleWorks 6 files keep their
   saved starts: AppleWorks 6 saved the layout it prints, so a count that differs there is our
   break that is off (re-flowing them made 6 of 800 private documents worse, none better;
   `docs/DEAD-ENDS.md`).
5. **A raised or lowered line is a point taller than its shift.** Helvetica 9–36 with
   superscript and subscript paragraphs, words and an empty superscript paragraph: the line
   grows by the shift (`round(0.2 × size)`) plus 1 pt, above for superscript and below for
   subscript, an empty paragraph too ("Press Release": the empty raised line above the title).
6. **Geneva and Palatino at 36 and 48 pt are measured.** The metrics generator
   (`metrics_specs.py`) gives wide fonts fewer repeats from 24 pt on (a line wrapped); Geneva
   36/48 prints lines of 48/64 pt (ascent 36/48), Palatino 36/48 lines of 40/52 (ascent 30/39),
   added to `measured.bin`. Geneva below 36 stays out (ADR 0046).

## Consequences

Numbers (against main a7ec4bc, `docs/learnings/print-comparison.md`): public word processing
148 → 150 same pages, layout 0.116 → 0.102, words 0.979 → 0.981, 23 documents better and none
worse; private 800 unchanged at 799 / 0.058 / 0.987 (8 documents moved by under 0.01,
baselines within half a point 90.0 % → 90.1 %). Text wrap applies only to objects AppleWorks
saved with wrap set; drawings keep their text-box wrap (ADR 0023).
