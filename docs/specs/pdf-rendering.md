# PDF rendering

`clarisworks-pdf` turns a parsed `Document` into PDF without any external program
(decision and library choice: [ADR 0016](../adrs/0016-pdf-rendering.md)), and into one
self-contained HTML page from the same layout ([ADR 0018](../adrs/0018-html-as-a-second-writer.md)).

## Pipeline

```text
Document ─> reading_order ─> FlowDoc { blocks: Paragraph | Media | Notes, warnings }
   │                              │
   │                              └─ flow_blocks: line breaking + pagination (layout/)
   ├─ hooks::placed_items / table_items / bitmap_items ─> absolutely placed items
   └─ hooks::header_footer_rects ─> header and footer on every page
                                  ▼
                 Vec<RenderPage { size, items: Vec<RenderItem> }>
                                  ▼
                 pdf_writer (krilla): glyph runs, images, paths ─> PDF bytes
                 html_writer: spans, PNG data: URIs, inline SVG  ─> HTML string
```

| Module | Responsibility |
|---|---|
| `style` | `TextStyle`, `FontFamily`, `Rgb`, `ParagraphFormat`, `TabStop`, `Paragraph` |
| `model` | `RenderPage`, `RenderItem::{TextBlock, Image, Shape, Table}`, `Rect` (points, origin top-left, y down) |
| `build/reading_order` | `FlowDoc`, `FlowBlock`, `MediaBlock`, `reading_order`: the page-free reading order |
| `build/text_runs` | text frame bytes + char runs to styled `Paragraph`s (CR ends a paragraph, 0x0b breaks the page) |
| `build/pictures` | PICT to RGBA (`oxideav-pict`), placeholder frame for undecodable pictures |
| `build/hooks` | the extension points below |
| `build/mod` | `build_pages_with`: ties it together |
| `layout/line_break` | greedy line breaking, tabs, alignment, indents, line spacing |
| `layout/flow` | `PageCursor`, `flow_paragraphs`: pagination |
| `layout/place` | `lay_out_block`: text inside a fixed box (frames, headers, cells), clipped |
| `fonts` | bundled Liberation fonts, Mac font-name mapping, `FontSet` measuring via `skrifa` |
| `pdf_writer` | draws the model with krilla; knows nothing about ClarisWorks |
| `html_writer` | writes the model as HTML (`write_html`); knows nothing about ClarisWorks |

Defaults today: US Letter (612 × 792 pt), 72 pt margins, serif 12 pt black, left-aligned,
tab stops every 36 pt, header box in the top margin's lower half, footer box below the body.

## Hooks to wire

All in `crates/clarisworks-pdf/src/build/hooks.rs`. Each is the only place its data enters
rendering; wiring one means replacing its body, nothing else.

| Hook | Signature | Today | Wire to |
|---|---|---|---|
| page setup | `page_geometry(&Document) -> PageGeometry` | US Letter, 72 pt margins | `Document.page: Option<PageSetup>` (`width_pt`, `height_pt`, margins) |
| page setup | `header_footer_rects(&Document, &PageGeometry) -> (Rect, Rect)` | middle of top margin / below the body | stored header/footer heights in the page setup |
| font names | `font_family(&Document, &CharRun) -> FontFamily` | CW 1–3 classic font numbers, else serif | `Document::font_name(run.font_id)` then `fonts::family_for_font_name` |
| char colours | `run_color(&Document, &CharRun) -> Rgb` | black | `CharRun.color` |
| rulers | `paragraph_format(&Document, &TextFrame, start: usize) -> ParagraphFormat` | default ruler | `TextFrame.paragraphs` (alignment, indents, spacing, tabs) for the paragraph starting at byte `start` |
| tokens | `token_text(&Document, &TextFrame, offset: usize, byte: u8) -> Option<String>` | `None` (control byte dropped) | footnote marks, page numbers, dates, merge fields |
| frames | `body_frames(&Document) -> Vec<&TextFrame>` | body frame, else all text boxes in file order | once `placed_items` places text boxes: body frame only |
| frames | `flows_after_body(&Document, &Picture) -> bool` | every embedded picture flows after the body | `false` for pictures the frame layout places |
| frames | `placed_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure) -> Vec<PlacedItem>` | none | `Document.graphics` per-page layout: text frames by zone id via `build::frame_block`, pictures via `build::picture_item`, shapes as `RenderItem::Shape` |
| tables | `table_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure) -> Vec<PlacedItem>` | none | `Document.spreadsheets`, `Document.databases` as `RenderItem::Table` (cells via `layout::lay_out_block`) |
| bitmaps | `bitmap_items(&Document, &PageGeometry) -> Vec<PlacedItem>` | none | `Document.bitmaps` (RGBA) as `RenderItem::Image` |

Footnote frames (`FramePosition::Footnote`) already flow as end notes after the body
(`FlowBlock::Notes`); real footnotes at the page bottom need `token_text` for the marks and a
per-page reservation in `flow_blocks`.

## HTML writer

Both writers read only `Vec<RenderPage>`, so a wired hook shows up in both. Entry points:
`write_html(&[RenderPage]) -> String`, `write_html_titled(&[RenderPage], &str)`,
`render_html(&Document, Encoding) -> Result<String, RenderError>` and
`HTML_CONTENT_SECURITY_POLICY`. Used by `cwk html`, WASM `renderHtml` and the document tab of
`cwk serve` (which calls `render_html` in-process and sends the policy as a header).

| Model | HTML |
|---|---|
| `RenderPage` | `<section class="page">`, `width`/`height` in `pt`, white, shadow, 16 pt gap |
| `TextSegment` | `<span class="t serif\|sans\|mono [b] [i]">` at `left: x`, `top: baseline - size`, `font-size`, `color`, `text-decoration`; baseline exact through `line-height: 0` and a `1em` `::after` strut |
| `ImageItem` | `<img>` with a PNG `data:` URI, scaled into its rect |
| `ShapeItem` | SVG `rect` (`rx` for round rects), `ellipse`, `line`, `polyline`, `polygon`; consecutive shapes share one page-sized `<svg>` |
| `TableItem` | `<div class="tbl">`: SVG grid path, then one `<div class="cell">` of spans per cell |

Font stacks: `"Liberation Serif", "Times New Roman", Tinos, Times, serif` (sans: Arial,
Arimo, Helvetica; mono: Courier New, Cousine, Courier); Liberation is metric-compatible with
the second name, so widths match the PDF where either is installed. Text, title and numbers
are escaped or formatted by the writer; the page has no script and no external URL, and its
`<meta http-equiv="Content-Security-Policy">` allows only `data:` images and inline styles.

## Fonts

| Mac / Windows name contains | Family | Bundled file |
|---|---|---|
| courier, monaco, mono, consolas, typewriter | mono | Liberation Mono |
| helvetica, geneva, chicago, arial, charcoal, system, ms sans serif, verdana, lucida, … | sans | Liberation Sans |
| anything else (times, new york, palatino, bookman, unknown) | serif | Liberation Serif |

Until font names are parsed, ClarisWorks 1–3 runs are named from their classic Mac font
family number (Inside Macintosh: Text, Font Manager: 0 Chicago, 2 New York, 3 Geneva,
4 Monaco, 16 Palatino, 20 Times, 21 Helvetica, 22 Courier, …). Evidence: corpus CW 1–3 runs
use ids 3, 16, 20 and 21, and libmwaw's `mwaw2raw` names Geneva, Palatino, Times and
Helvetica in the same files. Later versions index a font table, so they stay serif.

Bold and italic select the matching file; underline and strike-through are drawn as bars;
outline, shadow, condense and extend are not drawn. Characters missing from the fonts draw
the `.notdef` box and are not searchable in the PDF (ADR 0016).

## Verification

- Unit tests: line breaking, tabs, alignment and indents, pagination, block clipping, font
  mapping, font coverage of all of Mac Roman, measuring.
- Integration tests (`crates/clarisworks-pdf/tests/`): synthetic documents through
  `build_pages` and `render_pdf`, re-read with `lopdf` (page count, extracted text), headers on
  every page, pictures after the text, every truncation length renders.
- `make pdf-smoke`: five corpus files through `cwk pdf`, checked with `pdftotext` when
  poppler is installed.
- Corpus (manual, 2026-12-29): 349 of 349 files render, 1 803 pages, all open in `pdfinfo`;
  7 picture warnings (the 7 PICTs `oxideav-pict` rejects). First pages were compared by eye
  with the 55 saved previews: text flow matches; differences come from the unwired hooks
  (centred titles and indents need rulers, drawings need graphics, zoomed previews show the
  window's zoom).
- HTML (`html_writer` unit tests: escaping, numbers, segment placement, shapes, grids, PNG
  and base64; `tests/html_test.rs`: every segment of a synthetic letter at its place, hostile
  text, CJK as text, every truncation length). Corpus (manual, 2026-12-29): 349 of 349 files
  through `cwk html` (1 805 pages, no `<script` anywhere); first pages of 12 varied files
  (AppleWorks 6 novel and form, drawings, letters with pictures, spreadsheets, databases,
  Japanese, ClarisWorks 1) screenshotted in Chromium next to `pdftoppm` renders of the PDF:
  same text positions, line breaks, pictures and shapes. The CJK file shows real text in HTML
  where the PDF has boxes.
