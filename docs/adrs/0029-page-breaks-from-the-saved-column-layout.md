# 0029. Page breaks from the column layout AppleWorks saved

Status: accepted (2026-12-29)

## Context

Our PDF had a different page count from the one AppleWorks stored in 158 of the 1,360 private
word-processing files (151 more pages, 7 fewer) and 5 of the 154 public ones. Breaking lines
with Liberation widths and QuickDraw line heights (ADR 0023) can never match the Mac's text
measurement exactly, and one line too many on a page moves every later page.

AppleWorks saves its own layout with each text frame: the child records at the end of a text
`DSET` zone, one per page column (`docs/format/text-frames.md`, "Stored page columns",
`TextFrame.stored_columns`): the first character of each column, its box, its line count and
used height. For single-column bodies the record count equals the stored page count in every
private file that has records.

Classification of the 158 private mismatches (counts only): all have saved columns; 116 of the
151 "more" have several sections or columns; 144 use mostly TrueType fonts (Times New Roman,
Arial …), 6 classic Mac families; 143 are one page over. Every remaining file after the steps
below lays its body out in AppleWorks 6 frames (`linked_frames`).

## Options

| | effect |
|---|---|
| Mac advance widths or a per-family width scale for line breaking | needs Apple's width tables (not freely licensed) or a calibration that still misses single lines; does nothing for sections and frames |
| Start each saved column at the character AppleWorks saved | exact page starts wherever the records match our columns; our lines may run a little past a frame's bottom when our fonts run taller |
| Trust our measurement, use the records only to report differences | no change in output |

## Decision

Start each page column at the character AppleWorks saved:

1. The body frame's paragraphs are cut at each saved column start (`build::paragraph_ranges`):
   the piece after the cut has no first-line indent, space before or list label, the piece
   before has no space after and its last line is justified like any inner line
   (`StoredBreak`). Repeated starts (a column AppleWorks left empty) count once each.
2. A body in AppleWorks 6 frames (`linked_frames`): when the saved columns are exactly as many
   as the chain's frames, each paragraph goes into the frame AppleWorks put it in
   (`frame_breaks::saved_frames`); an empty saved column leaves its frame empty, and lines that
   run past a frame's bottom stay in it instead of pushing all later text on. This also holds
   for a body saved as a single frame.
3. A body that flows through our own page columns (`layout::flow`) moves to the next column
   at a saved start unless it is at a column top already.
4. An object whose bottom edge lies exactly on a page break belongs to the page above
   (`layout/pages.rs`); libmwaw's rule, which we followed, moved short frames that fill a page's
   last points onto a new page.

Records that do not validate, other frames, and chains whose frame count differs from the
saved column count keep the measured layout.

## Consequences

- Private set: pages equal to the stored count 1,202 → 1,355 of 1,360 (more 151 → 5, fewer
  7 → 0); visual 1,210 → 1,222 of 1,364. Public: 149 → 153 of 154. Differential unchanged.
- A frame whose saved text runs taller in our fonts overflows its bottom edge a little rather
  than moving lines on (visible only when the page is full to the margin).
- Documents edited by other programs after AppleWorks saved them could carry a stale layout;
  the records are validated (never decreasing, within the text) and must match the frames.
- Still open: 5 private files whose rectangles lie on a page after the stored count (in
  nested groups); one public mail-merge stationery prints fewer pages than stored.
