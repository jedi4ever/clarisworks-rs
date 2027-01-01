# How it got good: a history in numbers

This is the story of clarisworks-rs from the first commit to today, told through the
measurements that drove it. The repository's own history begins on 29 December 2026 at
09:36; everything below happened in the following 79 hours, mostly by AI agents working in
parallel branches, each change kept only if a number improved and nothing else got worse.

Two sets of documents keep coming back:

- the **public corpus**: 349 ClarisWorks and AppleWorks files from public collections, in
  the repository;
- the **private set**: about 1,368 of the maintainer's own AppleWorks 6 documents, which never
  leave the test machine. Only counts are ever reported about them.

## The timelapse

![A timelapse of the first 79 hours: 64 capability tiles in five columns (read the file, pictures, layout and print, outputs and apps, proof) turn from grey to amber to green at the merge that landed them, next to the libmwaw parity table's 65 rows and four bars for the rulers; it ends with all 64 green, after charts, character styles, presentations, line spacing, text wrap, database fonts, the 1.0.0 release and clip-art libraries landed on the second afternoon, the night and the third day.](media/timelapse.gif)

The whole project as a 93-second film ([MP4](media/timelapse.mp4), [last frame](media/timelapse.png)):
each tile turns amber when part of it landed and green when it was done, at the time of the
merge into `main`; the small squares are the rows of the libmwaw parity table
([learnings/libmwaw-parity.md](learnings/libmwaw-parity.md)) at each of its commits. The night
without merges is skipped. Regenerate with `make history-timelapse` (the checklist and
captions are in [history/capabilities.toml](history/capabilities.toml) and
[history/captions.toml](history/captions.toml)).

## The progress chart

![Four measurements over the 62 hours: text like libmwaw's climbs from 46 % to 86 % in the first four hours; page 1 like AppleWorks's saved preview from 27 % to 90 % by the evening; after the emulator arrives, words in place in AppleWorks's own print jump from 78 % to 98 % overnight, and the share of public files with AppleWorks's page count from 76 % to 99 % the next morning. Dashed lines mark the milestones.](media/progress.svg)

Each line is one ruler, in the order they were invented; a line starts when its ruler
existed and steps up at the merge that moved it. Regenerate with `make history-chart`
(the data is in [history/measurements.toml](history/measurements.toml)).

## The timeline

Every row is a merge into `main` (or the first commit), with the measurement of that moment.
Times are UTC.

| When | What landed | The number at that moment |
|---|---|---|
| **29 Dec** | ***Morning: read the file*** | |
| 09:36 | First slice: header, text frames, character runs, CLI, WebAssembly | text like libmwaw's: 159 of 346 files |
| 10:38 | Pictures, painting bitmaps, embedded EPS | pictures: 143 found by both, 22 only by us |
| 10:45 | Spreadsheets and databases as CSV | tables like libmwaw's: 90 of 92 |
| 10:50 | Native PDF renderer | |
| 10:53 | Page setup, fonts, encodings, rulers, styles | text: 249 of 346 |
| 11:49 | HTML writer | |
| 11:53 | `cwk serve`, the web viewer | |
| 11:55 | macOS and Linux builds | |
| | ***Midday: look like the original*** | |
| 12:08 | Graphics: shapes, lines, groups | |
| 12:58 | Picture placement, QuickTime pictures | page 1 like the saved preview (private): 363 → 1,128 of 1,364 |
| 13:43 | More of libmwaw's text features | text: **298 of 346**, where it still stands |
| 13:57 | QuickDraw font metrics, section columns, text wrap | preview: 1,199 |
| 14:36 | libmwaw parity: summary, cell formats, list labels, fields | |
| | ***Afternoon: pages*** | |
| 16:17 | Page fields, footnotes, sub- and superscript | preview: 1,210; page counts as stored: 1,202 |
| 17:16 | Static web viewer: everything in the browser | |
| 17:35 | Page breaks from the saved columns; graphics round 3 | preview: **1,226 (89.9 %)**; page counts: 1,355 of 1,360 |
| | ***Evening: grown-up tooling*** | |
| 20:26 | Conventional CLI help; NOTICE, licences, release CI | |
| 21:24 | SDK docs for Rust and JavaScript | |
| 21:50 | AppleWorks 6 in an emulator: real prints as ground truth | public words in order: WP 97 %, drawings 65 %, sheets 22 %, databases 23 % |
| 23:44 | A natural library API: `open`, `text`, `to_pdf` | |
| **30 Dec** | ***Night: fix the ruler*** | |
| 00:49 | AppleWorks asked Mac OS for 5 MB; now 320 MB | 40 of 40 failed documents print |
| 02:06 | Paper from the print record; words read in drawing order | private words: **77.5 % → 97.8 %**; odd-sized pages 369 → 5 |
| | ***Morning: four kinds in parallel*** | |
| 07:23 | Desktop app for macOS, Linux and Windows | |
| 08:10 | Word processing: whole-point widths, print-time dates | private layout 0.087 → 0.076; page counts 797 → 799 of 800 |
| 08:20 | Spreadsheets: their saved print settings | page counts 35 → **49 of 50**; words 22 → 82 % |
| 08:24 | Drawings: the whole page grid | page counts 68 → **95 of 95** |
| 10:04 | Databases: the current layout | page counts 8 → **44 of 44**; words 23 → 95.5 % |
| | ***Late morning: what's left inside the page*** | |
| 11:07 | MIT licence; the repository goes public | |
| 11:14 | Spreadsheets inside drawings and text, pictures turned and mirrored | drawings layout 0.083 → 0.063, words 96.3 → 98.0 % |
| 11:25 | PDF pictures drawn as pixels in every output (hayro) | |
| | ***Afternoon: parity*** | |
| 14:17 | HTML and SVG pages agree with the PDF; the viewer on GitHub Pages, embeddable | SVG pages vs PDF: 0.41 → 0.03 |
| 15:58 | The Mac's own font widths, measured in AppleWorks | |
| 16:41 | Charts: bars, lines, pies, axes and legends from the charted cells | spreadsheets words 82.2 → 82.7 % |
| 16:45 | Character styles, section headers and footers, AppleWorks 6 tables | private words **98.0 → 98.7 %** |
| | ***Evening: proof and shipping*** | |
| 17:36 | `curl \| sh` install script, `cwk version`, `cwk self-update` | |
| 18:18 | Browser end-to-end tests in Rust; they gate every Pages deploy | 35 tests |
| 18:19 | Code coverage per crate, with a gate | parser lines 95.6 → **98.9 %**, renderer 93.4 → 98.3 % |
| 19:26 | Spreadsheet and database text: every difference from libmwaw classified | text **298 → 306** of 346; **342** with libmwaw's reviewed bugs allowed |
| 20:47 | AppleWorks 6 presentations: slides, master, notes | 15 template slides: page count 6 of 6, words 98.5 % |
| 20:48 | Docker image and Homebrew tap, ready for the first release | |
| 20:51 | Line spacing as AppleWorks prints it, measured on 69 documents | synthetic lines within half a point: 21 → **97 %** |
| 23:50 | Viewer: a grid of all pages, an info pane with page and picture thumbnails, the page in the URL | 44 browser tests |
| **31 Dec** | ***Night: the weakest kind*** | |
| 01:41 | Spreadsheets printed as AppleWorks prints them; AppleWorks's repeated words counted once | spreadsheet layout **0.204 → 0.081**, words 92.5 → **98.9 %** |
| 03:18 | Text wraps around frames; inline graphics; stale saved columns re-flowed in older files | word-processing layout **0.116 → 0.083**; page counts **150 of 151** |
| | ***Morning: 1.0*** | |
| 06:05 | `cwk serve` gets the page grid, info pane and page in the URL | 48 browser tests |
| 07:40 | Database field fonts as AppleWorks prints them; long values clipped | database layout **0.148 → 0.045**, words 95.6 → 99.3 % |
| 07:50 | Irregular wrap follows the shape's outline | synthetic layout 0.123 → 0.045 |
| 08:38 | Coverage back above its gate, with tests for every merge of the night | parser 99.0 %, renderer 98.8 %, wasm viewer 100 % of lines |
| 09:04 | **Release 1.0.0**: CLI for macOS, Linux x86_64 and ARM, desktop app for macOS, Windows and Linux, a container image | install script, `cwk self-update` and `docker run` checked against it |
| 10:31 | Drawings wrap text frames only where AppleWorks 6 does (documents with linked frames) | synthetic drawings 0.180 → 0.031 |
| 10:38 | Database headers and footers, text drawn from pictures, tool icons at one pixel a point | database layout 0.045 → **0.041**, words **99.6 %** |
| | ***Afternoon: what else is out there*** | |
| 12:01 | CI green again: a browser test clicked a button before it was enabled | 48 browser tests, coverage above its gate |
| 13:20 | A survey of every other ClarisWorks reader, by licence | we open 349 of 349, libmwaw 346; 38 new public samples |
| 15:12 | Old databases' dates and times; who created a file, and its PRONOM id; LibreOffice's test files in the corpus | corpus 346 → 362 files; text like libmwaw's 320, tables 98 of 100 |
| 15:21 | Text a frame clips is never printed; the frame's own linkable bit decides drawing wrap | drawings words 98.2 → 98.5 % |
| 15:28 | Underline, outline and shadow make lines deeper; spreadsheet headings as printed | word-processing layout **0.079 → 0.042**; sheets **50 of 50** pages; private lines within half a point 90.1 → **93.5 %** |
| 16:00 | Clip-art libraries read: 54 public files no other tool opens | 1,173 entries, one contact sheet each |
| 17:53 | **Release 1.1.0** | CLI, desktop app, Docker image; self-update from 1.0.0 checked |
| | ***Evening: the last line breaks*** | |
| 21:03 | A tab before a hanging indent goes to the indent; fonts a Mac lacks lay out as Geneva; page numbers from the document's start page; words a clip hides no longer counted | word processing **151 of 151** pages, layout 0.039; private lines within half a point 93.5 → **95.0 %** |
| 21:09 | Database objects on whole points; right-aligned cells 2 points in; AppleWorks 6 tables read row by row | databases layout 0.041 → **0.035**; spreadsheets words **99.7 %**; text like libmwaw's 321 of 362 |
| 22:36 | **Release 1.2.0** | self-update from 1.1.0 checked |
| 23:15 | Drawn objects on whole points with a square pen; patterns start at the shape's corner; the master page once | drawings layout 0.051 → **0.045** |
| | ***1 January: Word and Excel*** | |
| 00:41 | **Release 1.2.1** | self-update from 1.2.0 checked |
| 12:09 | `cwk docx` and `cwk xlsx`: our own DOCX writer (docx-rs failed two of five hard cases), `rust_xlsxwriter` for Excel; every export rendered by OnlyOffice and scored like the print | 365 of 365 public files export and open; drawings' DOCX 0.034 layout against our PDF; 97.9 % of formulas translated |
| 16:05 | Export fixes found in the side-by-side gallery: letterheads inside a body frame, spilled sheet cells, fills over tables, footers | documents missing words in the render 60 → 25; spreadsheets' DOCX words 79 → 99.8 % |

### Two curves

Private set, page 1 like AppleWorks's saved preview (of 1,364 documents):

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f6fdf"}}}}%%
xychart-beta
    title "Page 1 like the saved preview (private set)"
    x-axis ["first", "placement", "frames", "QuickTime", "metrics", "footnotes", "columns", "round 3"]
    y-axis "documents" 0 --> 1364
    line [363, 994, 1117, 1128, 1199, 1210, 1222, 1226]
```

Words found in the same order as AppleWorks's own print: the first emulator score (orange
line) and now (blue bars), in percent, for the public corpus by kind and the 800 private
documents:

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f6fdf, #e8590c"}}}}%%
xychart-beta
    title "Words in place: first emulator score and now"
    x-axis ["word processing", "drawings", "spreadsheets", "databases", "private"]
    y-axis "percent" 0 --> 100
    bar [98.2, 98.6, 99.7, 99.6, 98.9]
    line [97, 65, 22, 23, 77.5]
```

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

## Act 6: parity, then shipping

The second afternoon went after the last rows of the libmwaw parity table and then after
everything a user needs around the parser.

**The last gaps** ([ADR 0051](adrs/0051-charts-drawn-from-their-cells.md),
[0052](adrs/0052-character-styles-and-record-pictures.md),
[0059](adrs/0059-presentations.md)). Charts are drawn from the cells they
chart, as AppleWorks prints them, where libmwaw draws none. Character styles inherit from their
parents. Presentations had no example anywhere, so an agent drove AppleWorks 6 in the emulator
by keystrokes and mouse clicks to make nine of them, one difference at a time.

**Who is wrong, us or libmwaw?** ([ADR 0056](adrs/0056-libmwaw-quirks-allowlist.md))
The 44 spreadsheets and databases whose text still differed were checked one by one against
AppleWorks's print. Two were ours to fix (`#DIV/0!`, picture ids printed as text); 36 were
libmwaw's, most of them one bug that drops formula results of 0. Those now sit in a reviewed
allowlist that fails the run if the difference ever changes.

**Line spacing** ([ADR 0057](adrs/0057-line-spacing-as-appleworks-prints-it.md)). Sixty-nine
synthetic documents printed by AppleWorks gave the rule: a line of *n* lines spacing is its
natural height plus the whole points of (*n* − 1) times its ascent. Every one of 3,618 measured
line steps fits.

**The night after** ([ADR 0061](adrs/0061-word-processing-layout-as-appleworks-prints-it.md),
[0062](adrs/0062-spreadsheets-printed-closer-to-appleworks.md)). Spreadsheets, the weakest
kind, turned out to be half a measuring problem: AppleWorks draws text that spills across
cells once for every cell it covers, so a quarter of its words were copies nobody could
match. Counting each drawn word once took spreadsheets from 82.7 % to 92.5 % before a line
of the renderer changed; spill across column bands, headers in the text area, the stored
date format and hairline borders took them to 98.9 %. In word processing, text now wraps
around frames with the gutter stored in one byte of the object, and older files whose saved
page breaks no longer fit are laid out again, as AppleWorks does when it prints them. The
same rule on AppleWorks 6 files made five private documents worse, so it stays off there:
their saved layout is the print.

**The third morning** ([ADR 0063](adrs/0063-database-field-fonts-and-clipping.md),
[0064](adrs/0064-irregular-text-wrap-follows-the-outline.md),
[0067](adrs/0067-text-frames-wrap-in-documents-with-linked-frames.md),
[0068](adrs/0068-database-headers-picture-text-and-paint-frames.md)). One database held most
of that kind's gap: AppleWorks prints every value of an old database that holds styled
values in Helvetica 12, whatever the field says. Drawings wrap their text frames only when
the document has linked frames. Then 1.0.0 went out at 09:04, and the same morning's
leads (database headers, text stored as pictures) landed on top of it.

**The third afternoon** ([ADR 0069](adrs/0069-chain-overflow-and-linkable-frames.md),
[0070](adrs/0070-face-line-heights-sheet-headings-and-page-clip.md),
[0072](adrs/0072-info-origin-pronom-and-survey-gaps.md),
[0073](adrs/0073-clip-art-libraries.md)). A survey of the other readers found nothing they
open that we don't, but 54 clip-art libraries nobody opens at all; they are read now. Most of
the private set's lines a point off had one cause: AppleWorks makes an underlined line a
point deeper (outline 1, shadow 2), measured on 87 synthetic documents. And Newsletter 1's
"missing" words turned out to be text AppleWorks draws under a frame's clip, which paper
never shows: another fix in the measurement, not the renderer.

**The third evening** ([ADR 0074](adrs/0074-hanging-indent-tabs-stale-columns-missing-fonts-and-page-numbering.md),
[0075](adrs/0075-sheets-databases-and-aw6-tables-as-appleworks-prints-them.md)). A new tool listed every line
AppleWorks breaks at another word: 378 in the private set. Half of them were one rule (a
tab before a hanging indent goes to the indent), most of the rest stale saved columns and
fonts the Mac lacks, which AppleWorks sets in Geneva. Databases were off by fractions of a
point everywhere because AppleWorks truncates every object to a whole point. What remains
in sheets and databases (0.03 to 0.05 a page) is about what an AppleWorks page scores
against itself shifted by one pixel. Drawings followed the same pattern an hour later
([ADR 0077](adrs/0077-drawn-objects-on-whole-points.md)): AppleWorks rounds every
edge, line end and group offset down to a whole point and draws with a square pen; 838
of 840 matched rectangles had been a fraction of a point off.

**The fourth day** ([ADR 0078](adrs/0078-word-and-excel-export.md)). Word and Excel export,
tested the way the renderer is: each DOCX and XLSX is rendered by OnlyOffice and scored
against our own PDF and AppleWorks's print, with a gallery that puts the three side by side.
The gallery found what the numbers hid: a letterhead that vanished because its words also
appeared in the body, and spreadsheet cells whose text landed in the neighbouring column.

**Shipping.** A `curl | sh` installer with self-update, a Docker image and a Homebrew tap waiting
for the first tag, browser tests in Rust that gate every deploy of the web viewer, and a
coverage gate. None of these moved a score; they make the scores usable.

## Where it stands

Scored page by page against AppleWorks 6's own prints, `main` at release 1.3.0 (the "was" column
is the first emulator score):

| Set and kind | Documents | Same page count | Layout difference (0 = same) | Words in place |
|---|---|---|---|---|
| Public word processing | 151 | **151** (was 148) | **0.039** (was 0.151) | **98.2 %** (was 97 %) |
| Public drawings | 95 | **95** (was 68) | **0.045** (was 0.158) | **98.6 %** (was 65 %) |
| Public spreadsheets | 50 | **50** (was 35) | **0.047** (was 0.594) | **99.7 %** (was 22 %) |
| Public databases | 44 | **44** (was 8) | **0.035** (was 0.690) | **99.6 %** (was 23 %) |
| Private, all word processing | 800 | **799** (was 797) | **0.052** (was 0.145) | **98.9 %** (was 77.5 %) |

On the private set, 95.0 % of printed lines sit within half a point of AppleWorks's
(public: 85.2 %).
Against libmwaw: the same text on 321 of 362 public files (357 counting libmwaw's reviewed
bugs), 100 of 100 tables, and every row of the parity table done, better, or not output by
libmwaw either.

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

What's next is in [specs/roadmap.md](specs/roadmap.md): about 100 private line breaks in Times and
Arial at 8 to 10 points, the pen inside ovals and arcs, wrap around groups and freehand shapes, a Japanese font for
Shift-JIS documents (parked), Word and Excel export (parked), and the last few documents of
each kind. Words are counted as AppleWorks draws them once (ADR 0062)
since 31 Dec; the earlier numbers above used the older count.
