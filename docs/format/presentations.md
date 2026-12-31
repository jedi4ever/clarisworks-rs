# AppleWorks 6 presentations

Presentation documents (header kind byte 5, AppleWorks 6 only; PRONOM `fmt/753`). Neither
the public corpus (349 files) nor the private set (1,367 AppleWorks 6 files) holds one, so the
facts below come from:

- **templates**: AppleWorks 6's six presentation stationery files (`Starting Points:Templates`
  on the installed disk: All About, Art, Elegant, Family Slide Show, Geometric, Hip;
  15 slides), decoded and printed in the emulator but never copied into the repository
  (Apple's files, like the corpus);
- **synthetic**: presentations AppleWorks 6 made itself in the emulator, driven by keys and
  mouse gestures (`tools/emulator/guest/make-slides.applescript` with `make_slides.py`, one
  thing varied per document; fixtures `crates/clarisworks/tests/fixtures/presentations/`);
- **libmwaw**: field positions from its debug dumps (`ClarisWksPresentation::readZone1/2`,
  "PresentationDef", "PresentationStr", "PresentationTitle") and its output (`mwaw2raw`,
  `mwaw2text`) on the same files.

Parser: `presentation.rs` (`Document::presentation`), `layout/slides.rs` (pages),
`layout/slide_text.rs` (plain text). Decision: [ADR 0059](../adrs/0059-presentations.md).

## The presentation zone

A `DSET` of kind 5, zone 1, with no records (record size 6) and a 52-byte header; its total
size field is 64 (all 6 templates and all synthetic files).

| Offset (from `DSET`) | Size | Field | Evidence |
|---|---|---|---|
| +0 | 4 | `DSET` | all |
| +4 | 4 | size: 64 | all |
| +8 | 2 | record count: 0 | all |
| +14 | 2 | record size: 6 | all |
| +16 | 2 | header size: 52 | all |
| +20 | 1 | zone kind: 5 | all |
| +22 | 2 | zone id: 1 | all |
| +24 | 16 | four memory addresses | not read |
| +40 | 4 | 0 (2 in one template) | not read |
| +52 | 4 | **background zone**: the drawing zone with the objects every slide shows underneath (Options > Edit Background) | 2 in every file; synthetic `pres-background`: the pasted picture lands there |
| +56 | 4 | **master group**: a graphics zone whose one object links the background zone | 3 (5 in Hip, whose background holds two groups 3 and 4) |
| +60 | 12 | an address and flags | not read |

## The slide lists

Right after the zone (its size + 8) come three lists. Each is a 32-bit count, then per entry:

| Size | Field |
|---|---|
| 4 | graphics zone id |
| 4 | 8 in every entry seen (a list that holds anything else is not read) |
| 4 | name length *n* |
| *n* | name (document encoding; the Controls palette shows it) |
| 4 | **transition**: the index in the slide's transition pop-up (0 None, 1 Box, 2 Circle, 3 Diamond, 4 Heart, 5 Star, 6 Keyhole, 7 Fade, …); 0 for master slides and notes pages. Synthetic `pres-transition` (Box): 1; Family Slide Show: 5 on its three slides |

1. **Master slides** (Controls palette, Masters tab: "Title", "Bullets", "Graphic", …).
2. **Slides**, in show order: "Untitled" unless renamed.
3. **Notes pages**, the *n*-th for the *n*-th slide (names empty). The notes page's thumbnail
   object (below) names its slide's zone too, and agrees in every file.

Then a folder record (the Controls palette's third tab): 32-bit 1, 32-bit 0, a 32-bit count,
a 32-bit name length and the name, "Untitled Folder" everywhere; not read.

## Slides, master slides and notes pages

Each is an ordinary graphics zone ([graphics.md](graphics.md)) with a 640 × 480 page record
(the slide size: AppleWorks's US Letter landscape page, 792 × 612, less 76/66-point margins).
Not every presentation keeps that page: LibreOffice's test presentation and libmwaw-regression
`presNimp` store portrait US Letter with margins 156, 30, 156, −58, the same 640 × 480 slide
running past the right edge; their page setup is read with the negative margin
([page-setup.md](page-setup.md)).

- A **slide**'s first object is a zone link to the master group (box 0, 0 – 480, 640; libmwaw
  calls it "master"); then the slide's own objects: text boxes, shapes, pictures. So the
  background is drawn first, underneath.
- A **master slide** has the same shape: master link, then placeholder objects ("My Title",
  "Bullet 1" …). AppleWorks copies them into a slide made from it (synthetic
  `pres-master-copy`: the text typed on the master is in the new slide's own text zone) and
  does **not** draw the master slide under its slides: a probe document whose master slide
  held an oval and a text box printed neither (2 pages). The template slides carry their own
  copies (Family Slide Show: master "Title Slide" and slide "Title" hold the same 8 objects).
- A **notes page** links the master group with an empty box, then holds a QuickTime-kind
  object (`PGOB` data: 32-bit slide zone id) at 160, 0 – 480, 240 (the slide at half size)
  and the notes text box at 160, 320 (Notes View, Shift-⌘-P; "Type notes here" by default).

## How AppleWorks prints a presentation

One page per slide, in show order, slides only (no notes pages, no master slides): the six
templates printed 15 pages for their 15 slides, the probe 2 pages for 2. Each page is the
document's paper (the print record's, as other documents), the slide at the top-left margin
at 100 %, and nothing outside the slide's 640 × 480 area: Family Slide Show's title bar
(−6.5 to 641.5 points wide) is cut at both slide edges. The background objects are under the
slide's own.

Compared page by page with `tools/emulator/compare.sh` (`compare_pages.py`): the 9 synthetic
documents, 11 pages, all with AppleWorks's page count, mean layout difference 0.007, all words
in order; the 6 templates, 15 pages, all with AppleWorks's page count, mean layout difference
0.131, words found 0.985 (Family Slide Show's big "25" and "TH" in a font we lack miss on one
page; 12 of the 15 AppleWorks pages were rasterised on A4 although the PostScript asks for US
Letter, which inflates their layout difference). Before this work we wrote 1 page for 5 of
the 6 templates.

## What we do

- `Document::presentation`: background and master zones, master slides, slides (name, zone,
  transition, notes zone). `Document::slide_text_zones(zone)`: the text boxes of a slide, master
  slide or notes page, master's left out.
- `Document::layout()`: one page per slide, its objects (background first) at the margins;
  with `Presentation::notes_pages` set, each slide's notes page (without the master) after it.
- Renderers (PDF, HTML, SVG, PNG): those pages, clipped to the content area like a drawing's
  grid cell; `RenderOptions::slide_notes` / `cwk pdf --slide-notes` adds the notes pages (off
  by default, as AppleWorks). Text that the slides place is never flowed again.
- `plain_text`: slide by slide, each slide's text boxes in drawing order, then its notes, a
  blank line between slides. `mwaw2text` writes the same words in the same order (all 6
  templates and all synthetic documents) with a `##### Page N #####` line between slides,
  which the comparison drops.
- Markdown: `## Slide N: name` per slide, its text boxes, then *Notes:* and the notes.

Not used: the transition (kept in the model, not drawn) and the folder record; the notes
page's half-size slide picture is not drawn (we draw the notes text box only).
