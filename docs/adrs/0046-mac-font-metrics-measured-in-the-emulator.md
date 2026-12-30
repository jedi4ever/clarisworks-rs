# 0046. Mac font metrics measured in the emulator

Status: accepted (2026-12-30)

## Context

ADR 0040 lays text out with whole-point glyph advances: each glyph's width in the bundled
Liberation face, rounded. On AppleWorks's own prints that is exact for 95 to 100 % of the
Arial 6–10 pt and Times New Roman 8–10 pt runs, but from 11 pt up the Mac's hinted widths
differ by a point for some glyphs (Times New Roman 12: 25 % of runs exact), and the classic
families (Times, Helvetica) have bitmap or hinted widths that are not their outline's. Those
widths were the main remaining cause of lines breaking at another word. The real widths are in
Apple's and Microsoft's fonts, which we may not ship (ADR 0029, 0031); the numbers QuickDraw
lays text out with are facts that AppleWorks's prints show.

Also open: 1,152 private lines where AppleWorks advanced a point more than us (Times New
Roman 12: 16 instead of 15).

## Decision

1. **Measure the Mac's own advances by printing synthetic documents.** A guest job
   (`tools/emulator/guest/metrics-documents.applescript`) makes one AppleWorks
   word-processing document per font, size and style through AppleWorks's AppleScript
   dictionary (synthetic text only: every Mac Roman character from 0x21 to 0xFF repeated
   between two `I` on its own line, plus a line of spaces), and prints it with the usual
   print loop (`print_docs.sh` with `CWK_EMU_JOB`). LaserWriter draws each line as one run
   spread to the width QuickDraw laid it out with, so `glyph_advances.py` reads each
   character's whole-point advance (line width minus the two `I`, divided by the repeat
   count) and the line height (baseline step) off the PostScript text positions.
   `metrics_specs.py` writes the specs; nothing but spec files goes into the guest.
2. **Ship the numbers, not the fonts.** `tools/emulator/metrics_table.py` packs them into
   `crates/clarisworks-render/src/fonts/mac_metrics/measured.bin` (format in `measured.rs`):
   per Mac family name, size and style the ascent, the line height and one byte per Mac
   Roman code 0x20–0xFF. It is a table of integer advances, measured facts about how the
   fonts lay out; it holds no glyph outlines, hinting or other font data, and no Apple output
   (PostScript, page images) is committed. A value that is not within 0.3 of a whole point
   (classic families printed with LaserWriter's own printer fonts, whose widths the driver
   does not know exactly) is stored as unmeasured.
3. **Use them for layout and drawing.** `MacFont` names the measured TrueType families too
   (Times New Roman, Arial, Courier New, Georgia, Verdana, Trebuchet MS, Comic Sans MS)
   besides the classic ones. `FontSet::advance` returns the measured advance when the run's
   font, whole size and bold/italic were measured and the character is Mac Roman, otherwise
   the rounded Liberation width (ADR 0040); condense/extend still add their point. Line
   breaking, tabs, alignment and justification use it, and the PDF writer spreads each run
   to that width as before. `FontSet::metrics` uses the measured ascent and height when they
   differ from the rule or face metrics (keeping the face's descent/leading split when they
   agree).
4. **The paragraph mark counts for the last line's height.** The return ending a paragraph
   has its own style; AppleWorks makes the paragraph's last line as tall as that style needs
   too (`Paragraph::mark_style`, `layout::line_build`). This explains a third of the
   one-point-taller lines.
5. **A lone text box saved with one line per paragraph keeps each on one line.** With the
   measured widths some titles come out a few points wider than their box (public "Index"
   stationery: 200 pt in 195.5), and AppleWorks still prints them on one line, as its saved
   column (`TextFrame::stored_columns`, line count) says. When that count equals the box's
   paragraphs, the box widens by what the widest line needs, up to a tenth of its width,
   growing away from the alignment edge (`build::stored_lines`). A single word wider than
   its box still breaks: AppleWorks's print breaks it inside the word although the saved
   count says one line (public "Social Studies" stationery).

Measured: Times New Roman, Arial, Times and Helvetica at 6–18, 20, 24 and 36 points;
Palatino, Courier, Courier New, Geneva, New York, Georgia, Verdana, Trebuchet MS and Comic Sans
MS at 9–14, 18 and 24 points; each plain, bold, italic and bold italic (544 documents; 510
usable, 34 wide-font documents wrapped a line). Shipped: 482 entries, 110 KB; Geneva is left
out because its wider digits, spread as AppleWorks spreads them, make our side of the word
comparison split dates and numbers in spreadsheets (public spreadsheets 0.822 → 0.818 words,
no line-break gain). Coverage and differences from the rounded widths:
`docs/format/text-measure.md`.

## Options not taken

| | why not |
|---|---|
| Reading widths out of the TrueType fonts LaserWriter embeds in the prints | that is extracting font software, and QuickDraw's widths are the hinted/bitmap ones, not the embedded linear widths |
| Running a TrueType hinter on Liberation to imitate the Mac's hinting | ADR 0040: no better at 9–10 pt; the Mac's fonts are not Liberation |
| Taller line heights for some characters (accented capitals, the lines with non-ASCII characters among the taller ones) | no measured line of a single character is taller than its font's line (all 226 lines of every document advance the same) |
| `.cwk` files from the fixture builders | AppleScript makes the documents in AppleWorks itself, so no file-format guess can make AppleWorks reject or reinterpret them |

## Consequences

Print comparison, main 485d84e → this ADR (same page count, mean layout difference, words
found in order; `docs/learnings/print-comparison.md`):

| Set | main | measured advances | + paragraph mark | + the other fonts (shipped) |
|---|---|---|---|---|
| private (800) | 799, 0.076, 0.980 | 799, 0.062, 0.981 | 799, 0.060, 0.981 | 799, 0.060, 0.980 |
| public word processing (151) | 148, 0.139, 0.973 | 148, 0.127, 0.974 | 148, 0.127, 0.974 | 148, 0.126, 0.974 |

Public drawings 0.083 → 0.081 layout (words 0.963), spreadsheets 0.211 → 0.210 (0.822),
databases 0.691 → 0.690 (0.259 → 0.260). Private lines within half a point of AppleWorks's
baseline 79.9 % → 89.9 %, 6 points or more off 11.6 % → 4.5 %, whole-line jumps 1,372 → 403;
the "1 pt less" jumps 1,152 → 765, so a third of the taller lines is explained.

Against main 182f435 (embeds, PDF pictures, MIT licence merged in), with decision 5; main
c3ae2b6 (writer parity, pages embed) scores the same on the public set, and so does this ADR
merged with it on both:

| Set | main 182f435 | this ADR |
|---|---|---|
| private (800) | 799, 0.076, 0.980 | 799, 0.060, 0.980 |
| public word processing (151) | 148, 0.136, 0.976 | 148, 0.124, 0.976 |
| public drawings (95) | 95, 0.063, 0.980 | 95, 0.059, 0.981 |
| public spreadsheets (50) | 49, 0.210, 0.823 | 49, 0.209, 0.823 |
| public databases (44) | 44, 0.160, 0.955 | 44, 0.154, 0.956 |

Documents better / worse (layout 0.02 or words 0.01 either way): public 56 / 11, private
101 / 3 (before decision 5: public 53 / 13). None of the 14 is a wrong line break of ours:

- Seven public stationery drawings lose 0.01 to 0.06 of their words while their layout
  difference falls (0.126 → 0.102 the most): `2. Click` comes out of our PDF as `2.Click`.
  Our run widths are AppleWorks's now, but spread with `ashow`'s equal share a glyph box of
  the 18 pt `2.` reaches 2.6 pt short of the next word, under `pdftotext`'s word gap (main:
  3.1 pt). It is our side of the measurement; `Click` starts 0.8 pt from AppleWorks's
  (main: 1.8).
- Three private files, the same on our side: two lose 1.4 and 1.8 points of words (Arial
  words split differently by `pdftotext`) while their layout gets better, and one (f0911,
  12 words of a spread bold title) whose letters `pdftotext` takes apart while its layout
  difference fell from 0.30 to 0.07.
- Four public word-processing files by layout only (words unchanged), each an error of
  ours that the new breaks uncover rather than cause: in two copies of one letter (f0023,
  f0024) every line now breaks where AppleWorks's does, which shows that AppleWorks spaces
  their 1.5-line paragraphs 19 pt apart where we use 1.5 × 14 = 21 (main broke one line
  fewer there, which hid the drift; open, `docs/format/text-measure.md`); in f0252 the lines fixed on page 1 show
  page 2 starting 24 pt lower than AppleWorks's, as in main; f0012 (a document without a
  font table, printed at 10.4 pt) breaks as in main and has every baseline nearer
  AppleWorks's (6 → 4 pt off at the top, 40 → 26 at the bottom), but scores 0.47 → 0.61.

The table adds 110 KB to the library and the WASM build. Fonts, sizes and
styles not measured keep ADR 0040's rounded widths; superscript and subscript runs at
whole sizes use the table at their reduced size. Measuring another font is one spec line and a
print run (`tools/emulator/README.md`). The ADR 0040 row "Hinted widths of the real Times
New Roman and Arial … not freely licensed" is answered by measuring instead of shipping them.
