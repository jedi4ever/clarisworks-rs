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
