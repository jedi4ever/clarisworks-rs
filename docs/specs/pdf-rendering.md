# PDF rendering

`clarisworks-pdf` turns a parsed `Document` into PDF without any external program
(decision and library choice: [ADR 0016](../adrs/0016-pdf-rendering.md)).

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
| frames | `body_frames(&Document) -> Vec<&TextFrame>` | **wired**: body frame; without one, the text boxes `Document::layout()` does not place | — |
| frames | `flows_after_body(&Document, &Picture) -> bool` | **wired**: embedded pictures no layout object places | — |
| frames | `placed_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure) -> Vec<PlacedItem>` | **wired** (`build/frames.rs`, `build/shapes.rs`): every `Document::layout()` object back to front — shapes with fill and line paint, text boxes via `frame_block` (a fifth taller: Liberation lines run taller than the Mac fonts), pictures via `picture_item`, painting frames as images; drawn before the body text so page-anchored shapes sit behind it | rotation, text wrap around objects, linked frame chains (only the first frame gets text), columns |
| tables | `table_items(&Document, Encoding, &PageGeometry, &dyn TextMeasure) -> Vec<PlacedItem>` | none | `Document.spreadsheets`, `Document.databases` as `RenderItem::Table` (cells via `layout::lay_out_block`) |
| bitmaps | `bitmap_items(&Document, &PageGeometry) -> Vec<PlacedItem>` | none | `Document.bitmaps` (RGBA) as `RenderItem::Image` |

Footnote frames (`FramePosition::Footnote`) already flow as end notes after the body
(`FlowBlock::Notes`); real footnotes at the page bottom need `token_text` for the marks and a
per-page reservation in `flow_blocks`.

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
