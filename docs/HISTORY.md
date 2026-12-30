# How it got good: a history in numbers

This is the story of clarisworks-rs from the first commit to today, told through the
measurements that drove it. The repository's own history begins on 29 December 2026 at
09:36; everything below happened in the following 25 hours, mostly by AI agents working in
parallel branches, each change kept only if a number improved and nothing else got worse.

Two sets of documents keep coming back:

- the **public corpus**: 349 ClarisWorks and AppleWorks files from public collections, in
  the repository;
- the **private set**: about 1,368 of the maintainer's own AppleWorks 6 documents, which never
  leave the test machine. Only counts are ever reported about them.

## Act 1: copying the homework (libmwaw as the reference)

The first ruler was [libmwaw](https://sourceforge.net/projects/libmwaw/), the import library
LibreOffice uses. It was used as a black box: run its tools, compare their output with ours,
never read its code (see [ADR 0002](adrs/0002-clean-parser-not-a-port.md)).

| Time (29 Dec) | Files whose text matches libmwaw's (of 346) | What changed |
|---|---|---|
| 09:36 | 159 | first slice: header, text frames, character runs |
| 10:35 | 197 | tokens: footnotes, merge fields, inline graphics |
| 10:59 | 249 | page setup, fonts, encodings, rulers, styles |
| 11:31 | 287 | one model for pages, tokens, colours and zones |
| 13:43 | **298** | where it still stands |

The other libmwaw comparisons settled within the first hour or two and have not moved since:
tables 90 of 92 identical as CSV, pictures 143 found by both with 22 found only by us and none
only by libmwaw, page size and margins equal for 341 of 345. The 48 text "differences" that
remain are mostly places where we decided libmwaw is wrong; there are 15 of those logged in
[learnings/upstream-issues.md](learnings/upstream-issues.md), from dropped table columns to
gradients drawn mirrored.

Matching libmwaw only proves we read what libmwaw reads. It says nothing about whether a page
*looks* like the original.

## Act 2: the thumbnail as a witness

AppleWorks 6 saves a small preview of page 1 inside every document. That gave a second,
independent ruler: render page 1, shrink it, and compare it with AppleWorks's own picture of
it (`tools/visual/`, [learnings/visual-checks.md](learnings/visual-checks.md)).

The first score on the private set was humbling: **363 of 1,364 (26.6 %)** looked alike. The
biggest cluster, 782 files, was charts drawn as a column of loose text because shapes anchored
to the page were not drawn at all.

| Step | Private page 1 like the preview | Pages equal to the stored count |
|---|---|---|
| first measurement | 363 | – |
| pictures at their source resolution, inline graphics in the text line | 994 | – |
| linked frames flowing line by line, column breaks | 1,117 | – |
| QuickTime JPEG pictures | 1,128 | 1,010 |
| QuickDraw font metrics, whole-point widths for other fonts | 1,199 | 1,173 |
| footnotes at the bottom of the page | 1,210 | 1,202 |
| page breaks from the columns AppleWorks saved | 1,222 | 1,355 |
| condensed and extended text, PDF pictures, graphics round 3 | **1,226 (89.9 %)** | 1,355 of 1,360 |

Some lessons from this act:

- A preview is drawn at whatever zoom the window had, so "too pale" and "too small" were often
  the thumbnail's fault, not ours. Every cluster was checked by eye on contact sheets before
  anyone touched code, and those sheets were deleted afterwards.
- AppleWorks saves where each column of text started. Using those stored breaks instead of
  recomputing them fixed 153 page counts in one go.

But a thumbnail is 128 pixels wide and shows only page 1.

## Act 3: asking AppleWorks itself

The best possible ruler is AppleWorks printing the document. So we built one: Mac OS 9.2.2 in
QEMU, inside Docker with no network, AppleWorks 6 installed by replayed clicks, printing to
PostScript files on its own disk ([ADR 0031](adrs/0031-appleworks-print-ground-truth-in-an-emulator.md),
[learnings/emulator.md](learnings/emulator.md)). One command builds it from nothing; ten
copies print in parallel, about 42 seconds per document.

Getting there had its own small dramas:

- Scripting AppleWorks's own `print` command fails in 6.0.4, always. Network printing
  delivered exactly one job and then looped. Printing to a file on the emulated disk works.
- The first big private run failed on **322 of 1,122** documents with "There is not enough
  memory to complete this operation." AppleWorks ships asking Mac OS for 5 MB. The fix edits
  its `SIZE` resource on the disk image to 320 MB, and the 40 failures we retried all printed.

The first page-by-page scores against those prints:

| Public corpus, kind | Same page count | Words in the same order |
|---|---|---|
| Word processing | 148 / 151 | 97 % |
| Drawing | 68 / 95 | 65 % |
| Spreadsheet | 35 / 50 | 22 % |
| Database | 8 / 44 | 23 % |

And on 800 private documents: 797 of 800 with the same page count, but only **77.5 %** of
AppleWorks's words found in order.

## Act 4: fix the ruler before the renderer

Most of that 77.5 % turned out to be the measurement, not the renderer:

| Fix (private set) | Words in order |
|---|---|
| first measurement | 77.5 % |
| read our PDF's words in drawing order, as AppleWorks's are read | 95.7 % |
| don't split a word where only its style changes (a comma in bold) | 97.4 % |
| break lines after a hyphen inside a word, as AppleWorks does | 97.8 % |

Other measurement bugs found along the way:

- 369 pages "differed in size". 148 documents were landscape, which the LaserWriter prints as
  a turned portrait page; the comparison now turns them. 64 documents store A4 in one place
  and Letter in another, and AppleWorks prints on the paper in the print record. That one was
  a real parser fix ([ADR 0039](adrs/0039-paper-from-the-print-record.md)), and it brought the
  pages of a different size from 369 to 5. (The thumbnail was also checked as a hint for the
  paper size: every one of the 853 is a window crop, so it can't tell.)
- AppleWorks draws a spreadsheet label that spills into empty cells once per cell it covers,
  so 10,984 of the 41,524 spreadsheet words counted as "missing" were copies.
- An improved word extractor had only been run in the agents' own copies; the shared
  reference files still held the old one, which made a merge look like a regression (96.4 %
  instead of 98.0 %). Now the reference is regenerated whenever the extractor changes.

## Act 5: four kinds, in parallel

With a trustworthy ruler, four branches went after the four document kinds at once.

**Word processing** ([ADR 0040](adrs/0040-text-laid-out-as-appleworks-prints-it.md)). Line
heights were already right; lines landed in the wrong place because they broke at different
words. AppleWorks measures each character at a whole-point width and the printer stretches the
run to match, so we do the same. Dates print as AppleWorks prints them, at the moment of
printing. Private lines within half a point of AppleWorks's: 73.5 % → 79.9 %.

**Drawings** ([ADR 0041](adrs/0041-drawing-page-grid.md)). AppleWorks prints the whole page
grid of a drawing, empty pages and slide pages included; we printed one or two. Hairlines
were read as zero width (they are 8.8 fixed point), frame fills were never painted, rotated
text stood upright.

**Spreadsheets** ([ADR 0042](adrs/0042-print-spreadsheets-with-their-saved-settings.md)). The saved print
settings turned out to matter for almost every file: 45 of 50 have the cell grid switched
off, 28 print column headings, 16 have a saved print range, and every multi-page one prints
across before down, while we printed down first.

**Databases** ([ADR 0044](adrs/0044-print-databases-in-their-current-layout.md)). AppleWorks
prints the current layout (header, a body per record, sub-summaries, footer), not a table.
Decoding which layout is current, the record list, the field objects and the summary fields
took the database score from the worst to among the best.

## Where it stands

Scored page by page against AppleWorks 6's own prints, `main` at `7cd0f08`:

| Set and kind | Documents | Same page count | Layout difference (0 = same) | Words in place |
|---|---|---|---|---|
| Public word processing | 151 | 148 (was 148) | 0.139 (was 0.151) | 97.3 % (was 97 %) |
| Public drawings | 95 | **95** (was 68) | **0.083** (was 0.158) | **96.3 %** (was 65 %) |
| Public spreadsheets | 50 | **49** (was 35) | **0.211** (was 0.594) | **82.2 %** (was 22 %) |
| Public databases | 44 | **44** (was 8) | **0.160** (was 0.690) | **95.5 %** (was 23 %) |
| Private, all word processing | 800 | **799** (was 797) | **0.076** (was 0.145) | **98.0 %** (was 77.5 %) |

On the private set, 1,622 of 1,962 pages are within 0.1 of AppleWorks's layout and 32 are
clearly different.

## What we learned about learning

- **Measure the measurement.** The single largest "improvement" in this history (77.5 % to
  95.7 %) changed no rendering code at all.
- **Ask the original program.** Neither libmwaw nor the thumbnails could have told us that
  AppleWorks prints spreadsheets across first, or prints on a different paper than the page
  it lays out on.
- **Keep the score honest.** A change that helped one kind and hurt another was narrowed or
  dropped (frame fills, for example, are painted in drawings only, because word-processing
  frames store white fills AppleWorks never paints). The dead ends are in
  [DEAD-ENDS.md](DEAD-ENDS.md).
- **Privacy is a design constraint, not a footnote.** Every private number above was computed
  on the test machine; no private text, name or page image is in this repository, which
  `tools/privacy/audit.py` checks across the whole history.

What's next is in [specs/roadmap.md](specs/roadmap.md): the Mac's own font widths at 11 pt
and above, charts, and the last few documents of each kind.
