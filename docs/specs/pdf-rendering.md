# PDF rendering

`clarisworks-render` turns a parsed `Document` into PDF without any external program
(decision and library choice: [ADR 0016](../adrs/0016-pdf-rendering.md)), and into one
self-contained HTML page from the same layout ([ADR 0018](../adrs/0018-html-as-a-second-writer.md)).

## Pipeline

```text
Document ─> hooks::table_items ─> the document's own table, from page 0 (spreadsheets, databases)
   ├─ reading_order ─> FlowDoc { blocks: Paragraph | Media | Notes, warnings }
   │                        └─ flow_blocks: line breaking + pagination (after the table pages)
   ├─ hooks::placed_items / bitmap_items ─> absolutely placed items
   └─ hooks::header_footer_frames / _rects ─> header and footer, laid out per page
                                  ▼
                 Vec<RenderPage { size, items: Vec<RenderItem>, clip }>
                                  ▼
                 pdf_writer (krilla): glyph runs, images, paths ─> PDF bytes
                 html_writer: spans, PNG data: URIs, inline SVG  ─> HTML string
```

| Module | Responsibility |
|---|---|
| `style` | `TextStyle` (with `mac_font`), `FontFamily`, `Rgb`, `ParagraphFormat`, `TabStop`, `Paragraph`, `SectionStart` |
| `model` | `RenderPage` (with an optional `clip`: a drawing page shows its cell), `RenderItem::{TextBlock, Image, Shape, Table}`, `Rect` (points, origin top-left, y down) |
| `build/reading_order` | `FlowDoc`, `FlowBlock`, `MediaBlock`, `reading_order`: the page-free reading order; notes numbered `[n]` |
| `build/text_runs` | text frame bytes + char runs to styled `Paragraph`s (CR, column and section breaks end a paragraph, 0x0b breaks the page); `frame_paragraphs_on_page` for text on a known page; `frame_paragraphs_for_layout` for text that flows (page-field placeholders, footnote marks carrying their note) |
| `build/run_style` | a character run's `TextStyle`: family, face, size, colour, width, Mac font, superscript/subscript rise and size |
| `run_field` | `RunField` (page number, page count, page in section, footnote mark) on runs and segments; `fill_page_fields` writes the page numbers after pagination |
| `layout/page_notes` | `PageNotes`: footnotes at the bottom of their mark's page under a rule, continued on the next page when long |
| `build/page_setup` | `PageSetup` to `PageGeometry` (sanity checks, printable-area margins); header/footer frames by zone id |
| `build/ruler_format` | a `Ruler` as `ParagraphFormat` (clamped lengths) |
| `build/tokens` | footnote marks, merge fields, page numbers (`PageNumbers`), placeholders for text that flows (`deferred_field`), section numbers |
| `build/table_grid`, `table_cells`, `table_fills`, `table_layout`, `table_item`, `table_pages` | the main table as cell text (formats, fonts and fills from each cell's style; stored column widths and row heights), then paginated `TableItem`s with fill rectangles under them |
| `build/sheet_print_grid`, `table_headings`, `table_borders`, `sheet_objects` | a spreadsheet's saved print settings: range, headings, grid, borders, page breaks, drawn objects on their page (ADR 0042) |
| `build/db_items`, `db_pages`, `db_field`, `db_widgets`, `db_clip` | a database printed in its current layout: parts per page and record, field values, checkboxes, pop-up menus, objects cut to their part's band (ADR 0044) |
| `build/sheet_frame` | a spreadsheet frame in another document: the cells it shows from A1 (or below the frame before it), cut at its edges, its fill before and border after them (ADR 0045) |
| `build/chart` | a chart: its own rectangle, grid, bars (stacked, 3D, shadowed; pictograms as bars), lines, markers, pie wedges, axes and value/category labels in the charted cells' number format, title and legend boxes (`docs/format/charts.md`, ADR 0051) |
| `build/bitmaps` | painting bitmaps as images |
| `build/pictures` | PICT to RGBA (`oxideav-pict`), placeholder frame for undecodable pictures |
| `build/hooks` | the extension points below |
| `build/mod` | `build_pages_with`: ties it together |
| `build/page_edges` | a drawing's objects that reach into a neighbouring page of its grid, copied there (each page is cut to its cell, ADR 0045) |
| `build/trailing_pages` | textless pages past a word-processing document's stored page count dropped (ADR 0040) |
| `layout/line_break` | greedy line breaking (`LineBreaker`: one line at a time, each for its own width), indents |
| `layout/line_build` | a broken line's segments, height (tallest run's metrics, spaced by `layout/line_spacing`) and alignment |
| `layout/line_spacing` | proportional spacing adds `floor((n − 1) × ascent)` below the line; fixed points are exact, three quarters above the baseline (ADR 0057) |
| `layout/tabs` | left, centre, right and decimal tab stops; leaders (dots, dashes, underscores) fill the gap up to the text |
| `layout/justify` | justified lines: slack shared by the spaces after the last tab |
| `layout/cursor` | `PageCursor`: next free position over a page's section columns and pages; wrap objects per page; a bottom reserve per page (footnotes) |
| `layout/flow` | `flow_paragraphs`: pagination through columns (section starts, column breaks, a saved column start moves on, ADR 0029) |
| `build/paragraph_ranges` | a frame's paragraph ranges; the body cut into pieces at the column starts AppleWorks saved (`StoredBreak`, ADR 0029) |
| `build/linked_frames`, `frame_breaks` | text through a chain of frames; with a matching saved layout each piece goes into its saved frame (`saved_frames`) |
| `layout/wrap` | text wrap: the free stretch of a line beside page objects (`free_span`, `fit_line`) |
| `layout/place` | `lay_out_block`, `lay_out_block_around`: text inside a fixed box (frames, headers, cells), clipped, wrapping around objects |
| `build/sections` | a frame's `TextSection`s as `SectionStart`s (columns, new page) on the paragraph after the section break |
| `build/wrap_objects` | the page objects text wraps around (body: all but its own frames; text box: those in front) |
| `build/run_font`, `build/frame_items` | a run's font name; one placed object as a render item |
| `fonts` | bundled Liberation fonts, Mac font-name mapping, `FontSet` measuring via `skrifa`; `mac_metrics`: classic Mac fonts' QuickDraw line metrics (ADR 0023); `advance`: whole-point glyph advances (ADR 0040) |
| `links` | `LinkTable` (mark index to target), `safe_url` (the `http`/`https`/`mailto` allow-list), `marks_at`, `mark_edges`: which link and bookmark cover a character (ADR 0028) |
| `build/paragraph_places` | `body_paragraph_places`: the body flow without drawing (page and top of each paragraph), for the Markdown writer and the heading outline |
| `pdf_writer` | draws the model with krilla; knows nothing about ClarisWorks. `links`: link annotations (URI or named destination) per line run of linked segments, a named destination per bookmark; `outline`: bookmarks in page order, else the body's headings nested by level |
| `html_writer` | writes the model as HTML (`write_html`); knows nothing about ClarisWorks. `links`: `<a href rel="noopener noreferrer">` around linked spans, `id` on a bookmark's first span |

Without data: US Letter (612 × 792 pt), 72 pt margins, serif 12 pt black, left-aligned, tab
stops every 36 pt, header box in the top margin's lower half, footer box below the body.

## Links and bookmarks

`TextStyle::link` and `TextStyle::bookmark` carry the index of the `Document::marks` entry
over the text (`build/text_runs` cuts runs at mark edges). The writers resolve them with the
`LinkTable` in `DocumentInfo`: only allowed URLs (`links::safe_url`) and links to a bookmark
that some segment carries are written; everything else stays plain text. A bookmark covers
the text from its position to the next bookmark, so its destination is the first text shown
at or after it (its own character is usually an inline graphic that draws nothing). The PDF
outline lists the bookmarks; without bookmarks (`DocumentInfo::for_pdf`) the body's headings
as the Markdown writer detects them. ADR 0028.

## Hooks

All in `crates/clarisworks-render/src/build/hooks.rs`. Each is the only place its data enters
rendering.

| # | Hook | Status | Data and rules |
|---|---|---|---|
| 1 | `page_geometry(&Document) -> PageGeometry` | wired | `Document.page`: size and margins. Rejected (US Letter instead) when a side is not positive or over 14 400 pt (PDF limit), a margin is negative, or less than 36 pt is left. Margins widen to the print record's imageable area when its paper is this page (34 of 343 corpus files: landscape and reduced pages store 0 margins) |
| 2 | `header_footer_rects(&Document, &PageGeometry) -> (Rect, Rect)` | wired (geometry only) | lower half of the top margin / below the body, from the real margins. The model stores no header or footer height |
| 2 | `header_footer_frames(&Document)` | wired | the frames `PageSetup.header_zone` / `footer_zone` name when the `DocInfo` was read (none when it names none), else the first frame of each position |
| 3 | `font_family(&Document, &CharRun) -> FontFamily` | wired | narrow and condensed names (Arial Narrow …) draw the family 82 % wide (`TextStyle.width`, a horizontal glyph transform; measured the same way), so tab-laid charts keep their lines; `Document::font_name` (font table v4–6, stored or classic Mac numbers v1–3) then `fonts::family_for_font_name` |
| 4 | `run_color(&Document, &CharRun) -> Rgb` | wired | `CharRun.color` (default palette), black without |
| 5 | `paragraph_format(&Document, &TextFrame, start) -> ParagraphFormat` | wired | the ruler of the paragraph run covering `start`: alignment, indents (right indent from the right edge), first-line indent, space before/after, proportional or fixed-point line spacing, tabs with alignment and decimal character. Lengths clamped to ±720 pt |
| 6 | `token_text(&Document, &TextFrame, offset, byte, Encoding, Option<PageNumbers>) -> Option<String>` | wired | footnote anchors `[n]` (citation order, only when the note frame exists, as `plain_text`), merge fields `«name»`, page number, page count and section number when the page is known (headers and footers are laid out per page); text that flows gets placeholders filled after pagination (`run_field`, ADR 0027); nothing for inline graphics and unknown tokens |
| 7 | `body_frames(&Document) -> Vec<&TextFrame>` | **wired**: the body frame unless `Document::layout()` shows it in frames (AppleWorks 6 keeps a body's columns and sections as a chain of frames showing zone 1, link index 0, 1, …); without a body, the text boxes the layout does not place | — |
| 8 | `flows_after_body(&Document, &Picture) -> bool` | **wired**: embedded pictures no layout object places | — |
| 9 | `placed_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure) -> Vec<PlacedItem>` | **wired** (`build/frames.rs`, `build/shapes.rs`): every `Document::layout()` object back to front — shapes with fill and line paint (gradient fills as PDF axial/radial shadings and SVG gradients, `build/gradient_fill.rs`; arrow heads, `build/arrows.rs`), in drawings each frame's own fill and border first (`frame_backdrop`), text boxes laid out in their frame (a fifth taller: Liberation lines run taller than the Mac fonts), pictures via `picture_item`, painting frames as images; drawn before the body text so page-anchored shapes sit behind it | rotation, text wrap around objects, wallpapers objects (shapes turn, ADR 0030, text boxes with their frame, ADR 0041, pictures with theirs and mirrored when their record says so, ADR 0045), wallpaper textures (their mean colour is drawn), file-defined patterns (mean colour), 65+. Two-colour patterns are tiled (`ShapeItem.fill_pattern`), QuickTime `PDF ` pictures (placeholder). embedded as vector pages (HTML: a grey stand-in). Inline graphics draw their text boxes too (laid out when lifted onto the page). Linked chains (`build/linked_frames.rs`): the body and linked text boxes fill their frames in link order, whole paragraphs at a time (a column break starts the next frame), overflow on new pages; later flow (pictures, notes) starts after the frames' pages. When the body's saved columns (`TextFrame.stored_columns`) are as many as its frames, each paragraph piece goes into the frame AppleWorks saved it in and lines that run taller stay in their frame (ADR 0029) pages |
| 10 | `table_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure)` | wired | spreadsheet or database **documents** only (zone 1): see Tables; a database with layouts prints its current layout (ADR 0044). Spreadsheet frames in other documents are placed items (hook 9, `build/sheet_frame`) |
| 11 | `bitmap_items(&Document, &PageGeometry)` | wired | painting **documents** only: each bitmap on its own page at one pixel per point, shrunk to the content area. Bitmaps in other documents are paint frames the graphics layout will place (hook 9), so they are skipped |

Footnote frames (`FramePosition::Footnote`) cited by a mark go to the bottom of the page of
their mark (`layout::PageNotes`, ADR 0027): under a 9 pt separator with a rule a third of the
width, each starting with its mark `[n]`; the body (single flow or AppleWorks 6 frame chain)
stops above them, a mark whose note does not fit moves to the next page, and a long note
continues at the bottom of the next page. Notes no mark cites flow at the end
(`FlowBlock::Notes`). The page-free `reading_order` (Markdown) still lists every note at the end.

## Paragraph layout

- Alignment left, centre, right; justify stretches every line except the last of the
  paragraph and lines ending at a soft break, sharing the slack among the spaces after the
  line's last tab.
- Tabs: left stops start the text at the stop; right, centre and decimal stops end, centre or
  put the decimal character of the text up to the next tab at the stop, never left of the tab
  position. Leaders are not drawn.
- Indents that leave less than 36 pt (a quarter of narrower boxes) are cut back.
- Line height (ADR 0023): the tallest ascent plus the largest descent + leading of the
  line's runs; a ruler spaced `n` lines adds `floor((n − 1) × ascent)` below it, one spaced
  in points makes it exactly that high, three quarters above the baseline (ADR 0057). Metrics are
  QuickDraw's whole points: the classic Mac families (Chicago, New York, Geneva, Monaco,
  Palatino, Times, Helvetica, Courier, Symbol) use the Mac OS 9.0 `GetFontInfo` values
  (Times 12: 9 + 3 + 0), every other font the Liberation face's ascent, descent and line
  gap each rounded (Arial 12: 11 + 3 + 0, Times New Roman 12: 11 + 3 + 1). Glyphs are still
  drawn, and widths measured, with Liberation.
- Glyph advances (ADR 0040): each glyph's Liberation width at its size rounded to a whole
  point, halves up, as QuickDraw lays text out; the PDF spreads a segment's glyphs to that
  width, as LaserWriter's `ashow` does (`docs/format/text-measure.md`).
- Pages: a word-processing document has no trailing pages past its stored page grid that
  hold no text (shapes anchored below the last page AppleWorks printed are left out).
- Sections (single-flow body): a section's paragraphs fill its columns (stored widths and
  gaps, scaled down if wider than the content area) left to right, then the next page; a
  column break (0x01) moves to the next column (ignored in one column); a section starts
  below everything on the page, or on a new page when it says so. No balancing.
- Text wrap: a line beside a wrap object (Regular or Irregular, by its bounding box plus a
  3-point gutter) takes the widest free stretch of its column, or goes below the object when
  less than 36 points are left. The body wraps around every wrap object on its page but its
  own frames and header/footer frames; a text box around the wrap objects drawn after it.

## Tables

The main table of a spreadsheet or database document comes first, from page 0; text that
flows (text boxes the graphics layout does not place yet) follows on the next pages.

- Cell text is the cell as ClarisWorks shows it (`Cell::shown_text`: number formats applied:
  currency, percent, dates), in the cell format's alignment (`General`: numbers right) and
  the font of the cell's style (default sans 9 pt); a database's cells are
  `Database::to_text`. Cell fills from the style's graphic style are drawn under the grid.
- Databases get a bold header row of field names, repeated on every page.
- Column width: a spreadsheet's stored widths (points); row height: its stored heights
  (14 pt unless listed, hidden rows of height 0 left out). Without stored widths: widest
  cell text + 6 pt, between 24 and 144 pt. Text whose right neighbour
  is empty spills over it (and, when the rest of the row is empty, to the content edge)
  and does not widen its column; other text is clipped by its cell.
- Empty trailing rows and columns are dropped. Columns that do not fit continue on further
  pages: each band of columns is printed down all rows before the next band.
- A spreadsheet with saved print settings (generations 4–5, ADR 0042) prints like
  AppleWorks instead: its print range (else A1 to the cell table's last row and column within
  the document size, empty rows kept), row and column headings and the cell grid only when the
  document shows them, cell borders, the default row height, saved row page breaks, pages
  across first, text on the row's bottom, right-aligned text running left over empty cells,
  and the drawn objects after the cells on the page that shows their place
  (`build/sheet_print_grid`, `table_headings`, `table_pages`, `table_borders`,
  `sheet_objects`). Markdown keeps the trimmed table.
- A database document with decoded layouts (generations 1–5, ADR 0044) prints its current
  layout instead of a table (`build/db_items`, `db_pages`, `db_field`, `db_widgets`,
  `db_clip`; `docs/format/database.md`): from the stored top-left margins (the `DocHeader`'s
  second pair when larger), the header part at the top of each page and the footer at its
  bottom, the body once per record of the record list (its order and found set), leading
  and trailing sub-summaries on sort-field groups and the grand summaries, a page break when
  a part would cross the footer (at least one part per page), only the first page when the
  header is taller than the page. Each part's objects are drawn in its band (objects reaching
  into later parts cut to each band); field boxes show the record's value in the object's
  font, format and alignment, checkboxes and pop-up menus as AppleWorks draws them, summary
  fields their formula over the group. Placed items (hook 9) and flowing pictures (hook 8)
  are empty for such documents. Markdown, CSV and text keep the table.
- A spreadsheet frame inside another document prints the cells it shows from A1 (or below
  the rows of the previous frame of the same sheet), in the sheet's widths, heights, styles,
  formats, borders and grid, cut at the frame's edges; its fill is painted before the cells
  in every kind, its border after them (`build/sheet_frame`, ADR 0045).

## HTML and SVG writers

All three writers read only `Vec<RenderPage>`, so a wired hook shows up in each; the PDF is
the reference drawing and `make writer-parity` measures the others against it (ADR 0049,
`docs/learnings/writer-parity.md`). Entry points:
`write_html(&[RenderPage]) -> String`, `write_html_titled(&[RenderPage], &str)`,
`render_html(&Document, Encoding) -> Result<String, RenderError>` and
`HTML_CONTENT_SECURITY_POLICY`. Used by `cwk html`, WASM `renderHtml` and the document tab of
`cwk serve` (which calls `render_html` in-process and sends the policy as a header).

| Model | HTML |
|---|---|
| `RenderPage` | `<section class="page">`, `width`/`height` in `pt`, white, shadow, 16 pt gap; with a `clip`, the items sit in a full-page `<div class="pc">` cut by `clip-path: inset(…)`; Reduce or Enlarge: the section is the sheet and a `<div class="sc">` scales the page onto it |
| `TextSegment` | `<span class="t serif\|sans\|mono [b] [i]">` at `left: x`, `top: baseline - size`, `font-size`, `color`, `text-decoration` (the PDF's bar thickness and underline offset), `letter-spacing` spreading the glyphs to the segment's width as the PDF does (no kerning, no ligatures); baseline exact through `line-height: 0` and a `1em` `::after` strut |
| `ImageItem` | `<img>` with a PNG `data:` URI, scaled into its rect |
| `ShapeItem` | SVG `rect` (`rx` for round rects), `ellipse`, `line`, `polyline`, `polygon`; consecutive shapes share one page-sized `<svg>`; lines under 0.75 pt one CSS pixel wide at any zoom (`vector-effect: non-scaling-stroke`), as PDF viewers draw them |
| `TableItem` | `<div class="tbl">`: SVG grid path, then one `<div class="cell">` of spans per cell |

Font stacks: `"Liberation Serif", "Times New Roman", Tinos, Times, serif` (sans: Arial,
Arimo, Helvetica; mono: Courier New, Cousine, Courier); Liberation is metric-compatible with
the second name, so widths match the PDF where either is installed. Text, title and numbers
are escaped or formatted by the writer; the page has no script and no external URL, and its
`<meta http-equiv="Content-Security-Policy">` allows only `data:` images and inline styles.

The SVG writer (`render_svg[_with]`, `write_svg`; `cwk svg`, WASM `renderSvg`) writes one
SVG document per page: the HTML writer's shape and grid elements, one `<text>` per segment at
its baseline (same font stacks and `letter-spacing`, narrow fonts squeezed by a `matrix`,
hollow and shadowed letters, the PDF's underline and strike-through bars as rectangles),
pictures as `<image>` `data:` URIs at full resolution, a `<clipPath>` per clipped cell and
cut page; Reduce or Enlarge sets the sheet as `width`/`height` over the page's `viewBox`.

## Fonts

| Mac / Windows name contains | Family | Bundled file |
|---|---|---|
| courier, monaco, mono, consolas, typewriter | mono | Liberation Mono |
| helvetica, geneva, chicago, arial, charcoal, system, ms sans serif, verdana, lucida, … | sans | Liberation Sans |
| anything else (times, new york, palatino, bookman, unknown) | serif | Liberation Serif |

ClarisWorks 1–3 runs without a stored name are named from their classic Mac font family
number (Inside Macintosh: Text, Font Manager: 0 Chicago, 2 New York, 3 Geneva, 4 Monaco,
16 Palatino, 20 Times, 21 Helvetica, 22 Courier, …). Evidence: corpus CW 1–3 runs use ids 3,
16, 20 and 21, and libmwaw's `mwaw2raw` names Geneva, Palatino, Times and Helvetica in the
same files.

Bold and italic select the matching file; underline (single or double) and strike-through
are drawn as bars; outline and shadow as hollow letters (over a filled shadow), condense and
extend as letter spacing. Characters missing from the fonts draw
the `.notdef` box and are not searchable in the PDF (ADR 0016). Symbol-font runs are decoded
as Mac Roman (the per-run `font_encoding_hint` is not used yet).

## Page setup notes

- Reduced or enlarged pages (Page Setup scale, e.g. teacurran `alice_50%`) are stored as a
  larger page (1224 × 1584 pt for 50 %); the PDF page is the physical sheet with the page
  drawn scaled onto it, as AppleWorks prints it (ADR 0039 addendum); HTML and SVG do the
  same (ADR 0049).

## Verification

- Unit tests: line breaking, tabs (all four alignments), justification, fixed line height,
  oversized indents, alignment and indents, pagination, block clipping, font mapping, font
  coverage of all of Mac Roman, measuring.
- Integration tests (`crates/clarisworks-render/tests/`): synthetic documents through
  `build_pages` and `render_pdf`, re-read with `lopdf`; one file per hook group
  (`hooks_page_test`, `hooks_style_test`, `hooks_ruler_test`, `hooks_token_test`,
  `hooks_table_test`, `hooks_bitmap_test`): page sizes and sanity fallbacks, printable-area
  margins, header frames by zone id, font families, colours, ruler mapping, footnote marks,
  merge fields, numbered footers on every page, tables paginated down and across, spilling
  text, painting images at natural and fitted size; every truncation length renders.
- `make pdf-smoke`: five corpus files through `cwk pdf`, checked with `pdftotext` when
  poppler is installed.
- Corpus (manual, 2026-12-29, all hooks above wired): 349 of 349 files render, 1 809 pages
  (1 805 before wiring; tables add pages, page setup removes some), all open in `pdfinfo`.
  First pages compared by eye with the saved previews: centred and coloured titles, indents,
  right-tab footers (`Page 1`), merge fields and footnote marks match; spreadsheets and
  databases print as grids. Painting bitmaps were checked by forcing three drawings to the
  painting kind: the images `pdfimages` extracts equal `cwk images` pixel for pixel.
- HTML (`html_writer` unit tests: escaping, numbers, segment placement, shapes, grids, PNG
  and base64; `tests/html_test.rs`: every segment of a synthetic letter at its place, hostile
  text, CJK as text, every truncation length). Corpus (manual, 2026-12-29): 349 of 349 files
  through `cwk html` (1 805 pages, no `<script` anywhere); first pages of 12 varied files
  (AppleWorks 6 novel and form, drawings, letters with pictures, spreadsheets, databases,
  Japanese, ClarisWorks 1) screenshotted in Chromium next to `pdftoppm` renders of the PDF:
  same text positions, line breaks, pictures and shapes. The CJK file shows real text in HTML
  where the PDF has boxes.
