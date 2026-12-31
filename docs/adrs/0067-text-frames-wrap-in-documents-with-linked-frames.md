# 0067. Text frames wrap only in documents with linked frames; thick lines keep a point more

Status: accepted (2026-12-31); rule 1 replaced by ADR 0069 (a frame wraps when its own text
zone is linkable, whatever else the document holds)

## Context

ADR 0023 wraps a text box round the wrap objects in front of it in every kind of document,
and a linked chain of frames (other than the word-processing body) wraps round nothing. ADR
0064 left three leads: drawings AppleWorks 6 made for its synthetic documents printed a text
frame full width under objects with wrap set in front of it, which our renderer wraps; round
a pen-8 line AppleWorks keeps about 2 points more than the model; freehand (smoothed open
polygons) and groups with irregular wrap were not measured.

Usage (`cwk json`, counts only). Public corpus, every printed document: a wrap object in
front of a text frame it overlaps in 4 files (drawings `Annual Report` f0036, `Newsletter 1`
f0187, `Newsletter 3` f0189, the spreadsheet `Purchase Order` f0226; 9 frame/object pairs)
and in one ClarisWorks 1 database layout (not wrapped by databases); 27 drawings have wrap
objects behind their frames only (label boxes), which no rule wraps. Private set: no object
sets wrap (ADR 0064), so nothing there changes. Rotated wrap objects: two text frames of
f0187. Irregular wrap on groups or freehand: none in either set.

## Decision

Measured in the emulator: AppleWorks 6's own prints of synthetic documents
(`tools/emulator/drawing_wrap_specs.py`, `guest/wrap-shapes-documents.applescript`), public
drawings saved again by AppleWorks 6 and printed (`guest/resave-print-documents.applescript`),
and public drawings with a rectangle with regular wrap added through AppleScript before
printing (`guest/modify-print-documents.applescript`); stretches per line from the prints'
word boxes.

1. **A text frame wraps round the wrap objects in front of it only in a document that has
   linked text frames** (any frame with link index above 0). In `Annual Report`, `Newsletter
   1` and `Newsletter 3` every frame wraps, lone (f0036 page 1 round a painting frame) or
   linked (f0036's two columns round a chart, f0189's column moved below a rectangle, f0187's
   columns round two turned text frames); a rectangle added through AppleScript makes a lone
   frame and a linked column of `Annual Report` wrap too, and `Newsletter 3` saved again as an
   AppleWorks 6 file and reopened still wraps. In drawings without linked frames nothing
   wraps: `Holiday Letter` (a rectangle over its body frame and over its title frames),
   `Business Plan` (6 pages) and `Direct Mail` (4 pages), and every drawing AppleWorks 6 made
   (`dw_*`: regular and irregular wrap, rectangle, oval, picture or text frame in front, the
   frame made first or last, printed at once or after saving and reopening). The spreadsheet
   `Purchase Order` (no links) prints its shadowed title twice and its notes under the
   rectangle in front of them. Choosing Options > Frame Links before adding the rectangle
   changes nothing either way, the file version does not decide it, and neither does any
   byte of the frame's record we compared. Word-processing documents keep wrapping their text
   boxes (unmeasured here; their body is a linked chain in AppleWorks 6 anyway).
2. **Linked chains wrap.** The frames of a chain take the wrap objects drawn after each frame
   on its page (`wrap_objects::chain_obstacles`), as the body's chain does (ADR 0061).
3. **A line keeps a point more from pen 2 on, right and below.** Lines with irregular wrap,
   pens 1, 2, 4, 8 and 12, gutters 0 and 5, vertical, horizontal and diagonal (`ln_*`): right
   of a vertical line at x the text starts at x, x + 2, + 3, + 5 and + 7 (plus the gutter), so
   the keep-out reaches half the pen plus 1 point right and below the line from pen 2 on, half
   the pen at pen 1; left of it the last word ends at x − half the pen − the gutter (316, 313,
   311 for pens 2, 8, 12 at gutter 5), so left and above only half the pen: QuickDraw's pen
   hangs right and below its point. With regular wrap a line keeps half its pen sideways (the
   text starts 9 points right of a pen-8 line at gutter 5), not the whole pen of a
   rectangle's box; above and below the whole pen fits the diagonal's lines best (1 of 17
   lines differs, 12 with half the pen).
4. **A turned object of a file saved before AppleWorks 6 wraps by its turned box**, grown by
   the pen and the gutter on all sides: f0187's column skips the lines from 11 points above a
   frame of 193.5 × 56 turned 16° to 11 points below its lowest corner (pen 6, gutter 5).
   AppleWorks 6 documents keep the unturned box (ADR 0064's synthetic prints, turned through
   AppleScript).
5. **Groups and freehand stay unmeasured.** AppleScript reaches no group command (`select
   menu item "Group"` fails with -10000 after selecting the objects) and AppleWorks 6's
   dictionary gives polygons no points, so neither can be made without driving the mouse;
   no corpus document uses either with irregular wrap. Open polygons take the line rule.

## Consequences

Synthetic documents (AppleWorks 6's prints, `drawing_wrap_specs.py`): 7 drawings, layout
0.180 → 0.031 (the 6 with wrap set better, the one without unchanged); 32 thick-line
documents 0.033 → 0.029, lines whose right-hand stretch starts elsewhere than AppleWorks's
159 → 12. Public (`docs/learnings/print-comparison.md`): drawings layout 0.055 → 0.054, words
0.983 → 0.982; spreadsheets words 0.989 → 0.990; word processing and databases unchanged; 4
documents changed: `Annual Report` 0.095 → 0.072, `Newsletter 3` 0.117 → 0.060, `Purchase
Order` 0.137 → 0.072 (words 0.797 → 1.000), and `Newsletter 1` layout 0.096 → 0.089 with words
0.673 → 0.559: its columns now hold the lines AppleWorks's hold, and the text they cannot
hold AppleWorks prints below the page edge, where the word list still counts it while our
drawing drops a chain's overflow (ADR 0041). Private 800 unchanged (799 / 0.058 / 0.988, no
object sets wrap).

Open: what in a document makes AppleWorks wrap its frames, beyond the linked frames that
mark it in every case measured (a Frame Links state stored somewhere, presumably); text boxes
of word-processing documents in front of objects; groups and freehand; AppleWorks prints a
chain's overflow below the page (f0187), which the word score counts.
