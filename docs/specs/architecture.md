# Architecture

## Crates

| Crate | Role | Depends on |
|---|---|---|
| `clarisworks` | parser library and model | `encoding_rs`, `serde` |
| `clarisworks-render` | layout model, line breaking (tabs, justification, text wrap), QuickDraw line metrics (ADR 0023), pagination through section columns, page breaks from the saved column layout (ADR 0029), footnotes at the page bottom and page fields filled after pagination (ADR 0027), page setup, rulers, tables (wrap and clipped cells), bitmaps, shape patterns and rotation, PDF pictures (ADR 0030), PDF writer, HTML writer ([pdf-rendering.md](pdf-rendering.md), ADR 0018), Markdown writer ([markdown.md](markdown.md), ADR 0026) | `clarisworks`, `krilla` (with its `pdf` feature: `hayro-write`), `skrifa`, `oxideav-pict`; bundled Liberation fonts |
| `cwk-cli` | `cwk info|text|json|images|table|svg|pdf|html|md|serve` | `clarisworks`, `clarisworks-render`, `serde_json`, `oxideav-pict`, `png`, `jiff` (local time for date fields, ADR 0024) |
| `clarisworks-wasm` | `parseToJson`, `plainText`, `renderPdf`, `renderHtml`, `renderMarkdown` (feature `pdf`) for browsers; `ViewerDocument` / `ViewerFile` for the static web viewer (`web/`, ADR 0032: parse once, then every tab) | `clarisworks`, `clarisworks-render`, `png`, `pulldown-cmark` (optional, feature `pdf`), `wasm-bindgen` |
| `differential` | corpus comparison with libmwaw | `clarisworks` |

## Library modules

| Module | Responsibility |
|---|---|
| `byte_reader` | `ByteReader`: bounds-checked big-endian reads, tag search |
| `header` | `Header`, `Generation`, `DocumentKind`, `parse_header` |
| `text_frame` | `TextFrame`, `parse_text_frame`: validates one text `DSET` zone |
| `stored_columns` | `StoredColumn`, `parse_stored_columns`: the page columns AppleWorks saved at the end of a text zone (ADR 0029) |
| `text_blocks` | length-prefixed blocks and chunk descriptors after a text zone |
| `char_run` | `CharRun`, `Face`, `parse_runs` |
| `token` | `Token`, `TokenKind`, `parse_tokens`: the token block and field names |
| `frame_position` | `FramePosition` from the text-type nibble |
| `encoding` | `Encoding`: Mac Roman, Windows-1252, Shift-JIS |
| `encoding_detection` | `EncodingChoice`, `Document::detect_encoding` |
| `plain_text` | joins the reading order (`layout::TextPiece`) and decodes control bytes the way libmwaw's text output does |
| `style` | `PageSetup`, `FontName`, `FontEncoding`, `Rgb`, `Ruler`, `ParagraphRun`, `StyleSheet`: page setup (`page_setup`, `print_info`), end table and STYL zone (`end_table`, `style_zone`, `record_list`), fonts (`font_table`, `font_encoding`), `colors`, `ruler`, `list_label` (`ListLabel`, `ListStyle`), `char_style` (`CHAR` records), `paragraph_run`, `style_sheet`; gradients (`gradient`, `gradient_defaults`: `Gradient`, `GradientShape`) and `GRPH` graphic styles (`graph_style`: `GraphStyle`) |
| `picture` | `Picture`, `PictureKind`, `PictureFormat`, `QuickTimeImage`, `Frame`, `find_pictures`: embedded PICT, the preview, QuickTime images (`$8200` opcode, `QTIM` records; `opcodes.rs`, `quicktime.rs`, `jpeg_frame.rs`) |
| `text_section` | `TextSection`: sections of a text zone (columns, header/footer zones) |
| `graphics/` | `GraphicsZone`, `GraphicObject`, `ObjectKind`, `ZoneKind`, `GraphicStyle`, `Rect`, `Point`: graphics zones, object records, shapes, polygons, patterns (`pattern_rows`), wallpaper colours (`wallpaper_colour`) |
| `layout/` | zone graph, roles, roots, libmwaw reading order (`TextPiece`), `Document::layout` pages |
| `bitmap/` | `Bitmap`, `find_bitmaps`: bitmap zone header, colour map, pixel layout, `to_rgba` |
| `postscript` | `PostScript`, `find_postscript`: length-prefixed EPS programs |
| `table` | spreadsheets and databases (ADR 0011, 0012): `find_tables` owner lookup |
| `table::cell_table` | `CTAB` / `COLM` / `CHNK` walk to cell slots, capped at 2^20 cells |
| `table::extended` | 80-bit extended to `f64` |
| `table::value` | `CellValue`, `Cell` |
| `table::sheet_cell`, `table::spreadsheet` | spreadsheet cells (gen 1–3 and 4–6 headers, style id), `Spreadsheet` (cells, stored column widths) |
| `table::formula`, `formula_text`, `function_names` | formula tokens to `Expr`, `=A1+B2` text, function ids |
| `table::list_zone`, `field`, `field_defaults` | list zones, field directory, per-field formula/choice blocks |
| `table::db_value`, `table::database` | database values, `Database` records |
| `table::render`, `number_format` | CSV and text writing, `%g`, 1904 dates, times |
| `table::cell_format`, `cell_display` | `CellFormat`, `NumberFormat`, `CellAlignment`: the `CELL` list and v1–3 cell formats; numbers written as shown (`Cell::shown_text`) and as libmwaw's text output |
| `table::sheet_geometry` | spreadsheet column widths and row heights |
| `summary` | `DocumentSummary`: title, author, keywords… of the v4–6 header |
| `marks/` | `Mark`, `MarkKind`, `MarkAnchor`, `parse_marks`: bookmarks, URL and document links of the v5 `MARK` zone (`docs/format/marks.md`, ADR 0028) |
| `document` | `Document`, `parse`: ties the pieces together |
| `error` | `ParseError` |

## `cwk serve` modules (`crates/cwk-cli/src/serve/`, ADR 0019)

| Module | Responsibility |
|---|---|
| `args` | `ServeOptions`, `parse_options`, `check` (refuses every interface without `--allow-any-host`) |
| `http/` | `request` (head parsing, 8 KiB cap, GET/HEAD), `response` (security headers), `server` (bounded worker pool, `catch_unwind` per request) |
| `paths` | `resolve_inside` (root confinement), query decoding, percent-encoding |
| `listing` | `Catalogue`: documents by extension or `BOBO` header, cached probes, `document()` lookup |
| `convert` | `Step`, `StepOutput`, `convert`: parse with `Limits::default()`, render one tab in memory |
| `conversions` | cache + running conversions: per-step threads, time budget, panic to failed step |
| `cache` | `ByteLru`: least-recently-used cache capped by bytes |
| `routes` | `App::handle`: `/`, `/file`, `/html`, `/pdf`, `/json`, `/md` and `/mdzip` (`routes_markdown`), `/asset`, `/assets/app.js` |
| `markdown_bundle`, `markdown_preview`, `zip` | the Markdown with `pictures/` (`Step::MarkdownBundle`), its filtered pulldown-cmark preview, the stored-only ZIP writer (ADR 0028) |
| `index_page`, `file_page`, `tabs`, `csv_table`, `html`, `style` | HTML: tree and search, tabs, tables, escaping, the style sheet |
| `file_view`, `file_nav` | where a document sits (neighbours, folder, positions); sidebar, breadcrumbs, previous/next bar |
| `viewer_frame`, `assets` | the viewer page frame (shortcut help, one `<script src>`) and the embedded `app.js` (ADR 0022) |
| `document_html` | the document tab's HTML (`render_html` once merged) |

## Principles

- Parsing never panics; invalid structures are skipped (`Option` chains), only an unusable
  header is an error.
- The model keeps raw evidence (offsets, raw bytes) so later layers can re-interpret it.
- One module per format structure, each under 200 lines, each with its format note in
  `docs/format/`.
