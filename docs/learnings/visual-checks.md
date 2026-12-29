# Visual checks: saved previews against our renders

Text differentials say nothing about layout. ClarisWorks/AppleWorks files often carry the
application's own render of page 1: AppleWorks 6 files store a preview thumbnail (`cwk images`
writes it as `<stem>-preview.png`). That thumbnail is a visual oracle for every such file,
including files no other tool reads.

## Method

1. Render with our tools: `cwk pdf` (page 1 rasterised with `pdftoppm -r 40 -f 1 -l 1`) or
   `cwk svg`.
2. Put each saved preview next to our page 1 and tile the pairs into one contact sheet
   (`montage`, labels = file number), 20–30 pairs per sheet.
3. Look at the sheet (a vision model works well) and note *systematic* differences, not single
   pixels: missing shapes or pictures, alignment, page orientation, colour, overlapping text.
4. Turn each systematic difference into a counted, fixable finding (which structure, how many
   files), then a test.

For private test files: build the sheets on the machine that holds the files, report only file
numbers and counts, and delete any copy of a sheet after looking at it.

## Limits of the oracle

- Previews are about 128 px window thumbnails at the window's zoom, not page renders: fine for
  layout, shapes, colours and orientation; useless for text content or font metrics.
- Only AppleWorks 6 files have one (55 of 349 public corpus files). The 13 public `blank_*`
  files share one empty preview, and the 9 `alice_NN%` zoom files have 8 different previews of
  the same page (see DEAD-ENDS).

## Findings so far (2026-12-29)

Public corpus (PDF renderer before the page-setup/graphics hooks were wired): word-processing
text and pictures in place; drawings blank; titles left-aligned where the preview centres them.

Private set (24-file sample of 1,367 AppleWorks 6 documents, mostly word-processing documents
holding charts):

| Finding | Files in sample | Cause | Owner |
|---|---|---|---|
| Charts (boxes, lines, coloured fills, text in boxes) render as a flat list of the box texts | most | page-anchored graphics in word-processing documents not placed in the PDF | graphics layout + PDF hooks 7–9 |
| Landscape page rendered portrait | 1 | page setup not yet used by the PDF | PDF hook 1 |
| Coloured text rendered black | 1 | character colour not yet used by the PDF | PDF hook 4 |
| A colour illustration rendered as a solid black square | 1 | picture/bitmap decoding (under investigation) | images |
| Plain text documents | several | — | match the preview |

Once the renderer changes, repeat the same sample (same seed) and compare sheets.

## Full comparison, 2026-12-29

Tooling: `tools/visual/` (README there). `run.sh CWK DIR WORK` renders every file with
`cwk images` and `cwk pdf`, rasterises page 1 at 40 dpi and scores each preview / page
pair; `WORK/report.txt` starts with one `visual score:` line to compare between runs.
Whole private set: about 30 s on 24 cores.

### Metrics

Both images are cropped to their content box (pixels darker than 240 in some channel)
before comparing, because previews are window thumbnails at the window's zoom.

| Metric | Meaning |
|---|---|
| `ink_preview`, `ink_ours` | mean darkness (1 - luminance) inside the content box, resized to 96 px wide |
| `colour_preview`, `colour_ours` | share of coloured pixels (max - min channel >= 48) in that box |
| `layout` | mean abs. difference of the two 32x32 darkness maps (means equalised) / sum of means; 0 = same, 1 = no overlap or one side blank |
| `aspect`, `narrower` | log ratio of the two content boxes' width/height (abs, signed: > 0 = ours narrower) |
| `pages`, `ours_landscape` | page count and orientation of our PDF (hints only: the preview shows page 1) |

Flags (`report.py`): `blank-ours`, `too-dark` (ours >= 0.15 darker), `too-light` (ours < half
the preview's ink), `colour-missing` / `colour-extra` (>= 5 points of coloured area),
`aspect` (> 1.65x), `layout` (>= 0.45). `match` = no flag. Our text at 40 dpi is lighter
than the thumbnail's (median ink 0.04 against 0.10 on the private set), so ink is
compared as a ratio, not a difference. A 24-file random sample of `match` files was
checked by eye: all alike. One-line public files score `aspect` about 0.4 (tiny content
boxes) and still match.

### Private set (1,367 AppleWorks 6 files, main at d0d9133)

`visual score: 363/1364 match (26.6%); median layout 0.651; no-page 0; blank-ours 32;
colour-missing 547; colour-extra 30; too-dark 29; too-light 694; aspect 413; layout 878`

Layout p10/25/50/75/90: 0.21 / 0.35 / 0.65 / 0.80 / 0.88. Our PDFs: 338 one page, 236 two,
793 more (the preview shows page 1 only, so page count is a hint, not a score).

Clusters (`symptoms.py`, first matching rule; examples looked at on contact sheets):

| Symptom (structural) | Files | Examples | Likely owner |
|---|---|---|---|
| Chart drawn as a list: boxes, connector lines and coloured fills missing, the box texts stacked in one narrow column (known; includes 1394) | 782 | 0064, 0108, 0318 | graphics placement: page-anchored shapes in WP documents (feat/graphics) |
| Text flow differs: section columns set as one column; or chart text in place but its lines and boxes missing | 88 | 0787, 0674, 0281 | text layout (section columns); graphics placement |
| Coloured element missing in an otherwise matching page: a picture in the text, table-cell or paragraph fills | 45 | 0437, 0641, 0580 | pictures in text frames; fills |
| Page 1 blank: the page holds only pictures (photos, maps, cover art) or a chart | 32 | 1083, 0975, 1328 | graphics placement: page-anchored pictures |
| Picture rendered as a solid black rectangle (known for 0155) | 21 | 0155, 0159, 0702 | picture decoding |
| Picture drawn about 1.5-2x too large (or cropped differently); the next pictures move off page 1 | 21 | 0557, 0567, 0442 | picture placement: frame size / crop |
| Rows of small side-by-side pictures stacked one per line in a narrow column | 12 | 1404, 1351, 1343 | picture placement / inline picture line breaking |
| Preview blank (nothing to compare) | 3 | 0528 | - |
| Match | 363 | 0002, 0434 | - |

Worst by metric: layout 0203, 0304, 0445; aspect 0158, 0562, 0641; colour lost 0975,
0304, 0592; ink lost 1328, 1083, 1345; too dark 0159, 0155, 0450.

### Public corpus (55 AppleWorks 6 files with a preview)

`visual score: 39/41 match (95.1%); median layout 0.277; no-page 0; blank-ours 2;
colour-missing 2; colour-extra 0; too-dark 0; too-light 0; aspect 0; layout 0`

14 previews are blank (the `blank_*` set and one alice file). The two misses are
`drawing_6.2.9_osx.cwk` (dexvert and teacurran copies): a drawing document whose page 1
is blank in our PDF (shapes and bitmaps of drawing documents not drawn yet).

### Placement branch (private set, 1,364 scored)

| Step | Match | Cluster changes |
|---|---|---|
| main b886b98 | 894 | colour-missing 124, chart-graphics-missing 107, picture-scale 103, text-flow 84, picture-black 22, pictures-stacked 18, page-1-blank 12 |
| extended PICT v2 decoded at its source rectangle | 903 | picture-scale 98 |
| inline graphics in their text line (object bounds size) | 994 | pictures-stacked 18 -> 0, chart-graphics-missing 101 -> 50 |
| linked frames flow line by line | 1008 | chart-graphics-missing 44 |
| merge main (QuickTime TIFF, encodings) | 1034 | picture-black 1 |
| column/section breaks start the next linked frame; frames keep their overflow when the text has a break for every frame left | 1117 | colour-missing 51, chart-graphics-missing 23 |
| merge main (QTIM JPEG records) | 1128 | page-1-blank 0; picture-scale 96, text-flow 63, colour-missing 53, chart-graphics-missing 22 |

Public corpus: 39 -> 41 of 41. The picture-scale cluster (= `colour-extra`) is now mostly
charts whose preview is drawn at a smaller window zoom with paler fills (sheets checked by
eye: same structure), plus spreadsheet cell fills; few real scale problems are left.

### Graphics branch 2 (private set, 1,364 scored)

| Step | Match | Cluster changes |
|---|---|---|
| main 764c1af | 1128 | picture-scale 96, text-flow 63, colour-missing 53, chart-graphics-missing 22, picture-black 2 |
| gradient fills (built-in table + document list), PDF shadings / SVG gradients | 1131 | colour-missing 51, chart-graphics-missing 21 (0064, 1002, 0977 match) |
| spreadsheet cell fills (`GRPH` styles) in measured columns | 1130 | 0657 match -> picture-scale (DEAD-ENDS) |
| + stored column widths, 14 pt rows | 1132 | chart-graphics-missing 18 (0653, 0654 match), picture-scale 97, text-flow 64 |
| text boxes in inline groups; arrow heads | 1132 | no change (no private file has an inline group with a text box; 10 public ones do) |

What the clusters hold now (contact sheets looked at, counts by eye):

- **chart-graphics-missing 18:** two pages whose only picture is a QuickTime `PDF ` image
  (0998, 1337: no decoder, a grey placeholder; the only `PDF ` codec files of the set); the
  rest are word-processing pages whose text flows differently from the preview (page breaks,
  columns: the layout branch), plus 0652 and 0696 (coloured spreadsheets now drawn with their
  fills; the preview window shows more columns than page 1).
- **colour-missing 51:** sampled 53 of the step before by eye: all but the three gradient
  files were the same structure, the preview drawn at a smaller window zoom; no paragraph
  fills were missing.
- **picture-scale 97:** 36 of them on one sheet: 31 are the same structure with the preview at
  a smaller window zoom (pale), 1 is a spreadsheet (0656), 0931 is a text page, and 0145,
  1016/1167 (one document twice) have a colourless preview of a page we draw as a coloured
  chart (a black-and-white thumbnail or a preview of another state; not a scale bug). No
  picture drawn at a wrong size was found.

### HTML size of photo documents

Pictures went into `/html` as full-resolution PNG data URIs. Now PNGs are shrunk to at most
2 pixels per frame point (box average), opaque ones are RGB, and a JPEG is kept unless a PNG
of it shrunk to the frame is smaller even uncompressed; each picture is decoded once per
layout. Private 1348 (72 MB file): 61.7 MB in 10.6 s -> 3.1 MB in 1.3 s; whole private set:
1,786 MB in 227 s -> 905 MB in 131 s (the largest files left hold JPEGs about the size of their frames, kept as stored).

### Layout branch: line heights, section columns, text wrap (private set, 1,364 scored)

`Pages` = word-processing files whose PDF page count equals the count AppleWorks stored in
the page setup (private 1,360 files, public 154).

| Step | Match | Pages (private / public) | Cluster changes |
|---|---|---|---|
| main 764c1af | 1128 | 1,010 / 112 | picture-scale 96, text-flow 63, colour-missing 53, chart-graphics-missing 22, picture-black 2 |
| classic Mac fonts advance by QuickDraw's `GetFontInfo` metrics | 1148 | 1,029 / 144 | text-flow 45, chart-graphics-missing 20 |
| section columns in the single-flow body | 1148 | 1,029 / 144 | none: the private multi-column bodies are AppleWorks 6 frame chains |
| other fonts: Liberation metrics each rounded to whole points | 1199 | 1,173 / 146 | text-flow 17, colour-missing 33, chart-graphics-missing 10, picture-black 1, picture-scale 104 |
| text wrap around page objects (bounding box) | 1199 | 1,173 / 146 | none on the private set; the public `Annual Report` body wraps around the skier |
| text boxes in their frame + 2 pt (reverted, DEAD-ENDS) | 1199 | 1,173 / 146 | none; the public `Annual Report` loses a line |

Public corpus: 41 of 41 at every step; differential unchanged (287 text, 143 pictures, 0
missed, 90 tables, 341 page setups). Private 1394 now fits on one page, as stored. Rounding
rules for TrueType fonts compared in DEAD-ENDS ("TrueType line heights ...").

### Re-run after a merge

```sh
tools/visual/run.sh target/release/cwk DIR WORK && head -1 WORK/report.txt
```

Compare the `visual score` line and the cluster counts at the end of `report.txt` with the
numbers above.

## libmwaw parity work (summary, cell formats, list labels, fields)

Private set, page 1 against the saved preview, `CWK_NOW=2026-12-29T12:00`: main (794daf2)
1128 / 1364 match; after the parity work 1131 / 1364 (aspect flags 15 → 11, layout 88 → 84;
colour flags unchanged). Only 7 private files are spreadsheets, so the table changes barely
show here; the public spreadsheets were checked by eye (formatted dates and percentages,
stationery blue input cells, stored column widths).

## Pagination: page fields, footnotes, script runs, tab leaders (ADR 0027)

Private set, page 1 against the saved preview, plus "our page count = stored page count" over
the 1,360 word-processing files with a stored count, after each step:

| Step | Visual | Pages = stored | Notes |
|---|---|---|---|
| main `dc56b74` | 1208 / 1364 | 1,173 | – |
| page fields in flowing text | 1208 | 1,173 | placeholders as wide as the stored count's digits: no line moves |
| superscript / subscript | 1208 | 1,173 | 21 private files; line heights grow only on lines with a raised run |
| footnotes at the page bottom | 1210 | 1,202 | 29 files now match, none lost; `colour-extra` 104 → 103, `layout` 24 → 23 |
| tab leaders | 1210 | 1,202 | no private file uses them |

Public corpus: 41 of 41 at every step; pages matching the stored count 146 → 149 of 154; the
cover-letter stationery shows its five notes under a rule at the bottom of page 1.
Differential unchanged (298 text, 143 pictures, 0 missed, 90 tables, 341 page setups).

## Page breaks from the saved column layout (ADR 0029)

Private set, same measures; main `41184a2` had 158 files off the stored count (151 more, 7
fewer). Steps:

| Step | Visual | Pages = stored (more / fewer) | Public pages | Notes |
|---|---|---|---|---|
| main `41184a2` | 1210 / 1364 | 1,202 (151 / 7) | 149 / 154 | – |
| saved column starts: pieces, frame chains and flow break there | 1205 | 1,273 (87 / 0) | 152 | 71 fixed, none lost; 13 visual losses, all two-column frame chains, 12 with an empty saved column (starts merged, later text one frame early) |
| each paragraph in the frame AppleWorks put it (empty columns stay empty; lines stay in their frame) | 1222 | 1,299 (61 / 0) | 153 | the 13 back; `too-light` 13 → 2, `layout` 32 → 20 |
| a bottom edge on a page break stays on the page above | 1222 | 1,345 (15 / 0) | 153 | short last regions of two-column sections had made a page of their own (46 files) |
| a body saved as one frame keeps its text in it | 1222 | 1,355 (5 / 0) | 153 | 10 one-frame bodies whose lines run taller in our fonts |

Classification of the 158 (counts only): 144 of the 151 "more" use mostly TrueType fonts,
6 classic Mac families; 116 have several sections or columns; 143 were one page over; all have
saved columns. The 5 left place rectangles (in nested groups) on a page after the stored
count. Differential unchanged at every step.

## Patterns, rotation, faces, cell wrap, PDF pictures (ADR 0030)

Private set, page 1 against the saved preview, and "our page count = stored page count":

| Step | Visual | Pages = stored | Notes |
|---|---|---|---|
| main `41184a2` | 1210 / 1364 | 1,202 | – |
| pattern tiles, rotation, wallpaper colours | 1210 | 1,202 | 14 files with patterned fills look as before at preview size; no rotated shape exists |
| condense / extend spacing, double underline, outline, shadow | 1218 | 1,213 | 255 files have condensed runs; 11 more page counts match, none lost; `colour-missing` 31 → 24 |
| table cells: wrap, one-line clip | 1218 | 1,213 | 7 private spreadsheets, none wraps |
| QuickTime `'PDF '` pictures as vector pages | 1220 | 1,213 | both files (0998, 1337) now match; `layout` 21 → 19 |

By eye (contact sheets, deleted after viewing): the two PDF pictures show the right content in
place; 8 chart files whose page count now matches look as their previews; the 12 patterned
files show the same grey tones as their previews. Public corpus: 41 of 41 after the last
step; the five spreadsheet stationery files with wrapping cells show their wrapped lines and
no longer cut a long single-line cell in mid-word. Differential unchanged (298 text, 143
pictures, 0 missed, 90 tables, 341 page setups).
