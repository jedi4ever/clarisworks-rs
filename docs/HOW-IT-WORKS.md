# How it works

## Pipeline

```text
bytes ─> parse_header ─────────────> Header { generation, kind }
   │
   └──> find every "DSET" tag ──> parse_text_frame (validate, else skip)
                                        │
                                        ├─ read_blocks: paragraph runs, char runs, tokens,
                                        │               descriptors, chunks
                                        ├─ parse_runs ─> Vec<CharRun> (invalid: kept empty)
                                        ├─ parse_tokens + field names ─> Vec<Token>
                                        └─ join chunks, drop final NUL ─> TextFrame.text (raw bytes)

   └──> header area: DocHeader, print record (scan), DocInfo ──> PageSetup
   └──> end table ─> STYL zone lists (v4–6) / header ruler list + FNTM zone (v1–3)
                       ─> fonts, rulers, StyleSheet; paragraph runs get ruler_id

   └──> every 32-bit length followed by PICT data ──> parse_picture (validate, else skip)
                                        └─ Picture { kind: Embedded | Preview, format, version, frame, data,
                                                     quicktime: $8200 image (codec, size, payload) }
   └──> every "QTIM" record (QuickTime objects) ──> parse_quicktime_record ─> Picture { format: QuickTimeRecord }
   └──> DSET zones of kind 4 ──> zone header, colour map, pixel block (depth from length)
                                        └─ Bitmap { width, height, bits_per_pixel, palette, pixels } ─> to_rgba
   └──> length + "%!PS-Adobe-… EPSF-" ──> PostScript { offset, data } ─> bounding_box

   └──> "DSET" kind 0 with exact sizes ──> parse_graphics_zone ─> GraphicsZone { objects }
                                        ├─ object records: kind, bounds, style, zone links
                                        └─ data after the zone: polygon points, PICT and QTIM offsets
   └──> every "CTAB" tag ──> parse_cell_table: COLM per column, CHNK per 64 rows (validate, else skip)
                                        ├─ owner = last spreadsheet/database DSET before it
                                        ├─ spreadsheet: parse_sheet_cell ─> Cell { row, column, value }
                                        │     formula tokens ─> Expr ─> "=A1+B2" text, saved result kept
                                        └─ database: field directory after the DSET, field blocks,
                                              parse_db_value per cell ─> records[row][field]

Document { header, text_frames, pictures, graphics, bitmaps, postscript, spreadsheets, databases,
           page, fonts, rulers, styles }
   ├─ layout::ZoneGraph (links, roots, roles) ─> text_reading_order ─> TextPiece list
   │     ─> detect_encoding() ─> plain_text(encoding)   (headers, frames, body, footnotes [n],
   │                                                     «fields», inline text boxes; tables as
   │                                                     tab-separated rows)
   ├─ layout() ─> pages of placed objects (absolute points, Document.page) ─> clarisworks-render layout
                                           ─> cwk images: PNG via oxideav-pict, else .pct
                                 ─> serde JSON               (cwk json, parseToJson)
                                 ─> clarisworks-render          (cwk pdf, renderPdf; cwk html, renderHtml; cwk svg, renderSvg)
```

PDF (`crates/clarisworks-render`, [specs/pdf-rendering.md](specs/pdf-rendering.md)):

```text
Document ─> reading_order ─> FlowDoc (paragraphs, media, notes, warnings)
         ─> layout: line breaking + pagination, plus hooks (frames, tables, bitmaps,
            header/footer) ─> RenderPage { size, items }
         ─> pdf_writer (krilla, subset Liberation fonts) ─> PDF bytes
         ─> html_writer (spans, PNG data: URIs, inline SVG) ─> one HTML page (ADR 0018)
Document ─> text_reading_order (zones) ─> markdown_writer: paragraph pieces per frame
            (styled text, breaks, note anchors, pictures) ─> blocks (headings, lists,
            paragraphs), pipe tables, pictures, [^n] definitions ─> Markdown (ADR 0026);
            page-anchored pictures between the paragraphs the body flow puts around them
Document.marks (MARK zone) ─> TextStyle.link / .bookmark ─> PDF link annotations, named
            destinations, outline; HTML <a href>, id; Markdown [text](url) (ADR 0028)
GraphicStyle patterns, rotation ─> ShapeItem.fill_pattern / stroke_pattern / rotation ─>
            PDF tiling patterns + transform; SVG <pattern> + rotate(); QTIM 'PDF ' ─>
            RgbaImage.pdf ─> embedded page (PDF, ADR 0030); hayro raster (HTML, Markdown,
            SVG, PNG; ADR 0047)
```

- `byte_reader.rs`: every read is bounds-checked and returns `Option`; the parser cannot panic
  on truncated or hostile input (tested by truncating fixtures at every length).
- Text stays as raw bytes in the model; decoding happens on output with a caller-chosen
  `Encoding` (ADR 0007), by default the one `detect_encoding` guesses (ADR 0010).
- `plain_text` follows libmwaw's reading order: footnote `[n]` markers with the note after the
  paragraph, merge fields as `«name»`, and the text boxes of inline graphics that libmwaw
  does not draw as pictures (ADR 0009, `docs/format/text-tokens.md`).
- Frames are found by scanning, not by walking the zone list (ADR 0005). File order is kept.
- Graphics zones are found the same way; the zone graph built from their links decides the
  reading order (libmwaw's send order, ADR 0014) and the page placement used by `cwk svg`.
  Every graph walk keeps a visited set, so cyclic zone links cannot loop.

## Verification loop

```text
make corpus  ─> corpus/files/<source>/<file>          (349 public sample files)
make oracle  ─> corpus/oracle/<source>/<file>.txt     (libmwaw mwaw2text)
make image-oracle ─> corpus/oracle-images/            (pictures libmwaw's debug build dumps)
tools/corpus/make_csv_oracle.py ─> corpus/oracle-csv/  (libmwaw mwaw2csv for tables)
make differential ─> reports/differential.md          (verdict per file, per kind)
                  ─> reports/images.md                (pictures: both / only libmwaw / only us)
                  ─> reports/encodings.md             (detected encodings vs reports/encodings-expected.txt)
                  ─> reports/tables.md                (cwk table CSV vs mwaw2csv, cell by cell)
make page-oracle  ─> corpus/oracle-pages/             (libmwaw's first page span, points)
                  ─> reports/pages.md                 (page size and margins, when the page oracle exists)
make coverage     ─> reports/coverage.md              (what libmwaw itself explains)
make code-coverage ─> reports/code-coverage-baseline.txt (Rust lines/regions run by the tests; docs/testing.md)
```

`make coverage` needs the full-debug libmwaw (`scripts/build-libmwaw-debug.sh`). Its `mwaw2raw`
writes `main-1.ascii`: one line per structure with offset, decoded fields and hex. Fields
libmwaw only names generically (`f0=`, `g1=`, `unkn=`, `dim?=`, `###`) are counted per zone
type: that ranking is the to-do list for reverse engineering.

To look at many documents by eye, `cwk serve --root DIR` serves a folder and shows every
`cwk` output of each document in tabs, with the problems of each conversion (parse errors, PDF
warnings, caught panics) above it (`docs/viewer.md`). Conversions run in process under
`Limits::default()` and are cached in memory by (path, mtime, size, tab). It replaced the
earlier Python viewer (removed, ADR 0019). A folder sidebar, previous/next links that keep the
tab and keyboard shortcuts make it quick to step through a large folder (ADR 0022).

Without a server, `web/` (`make web`, `docs/web-viewer.md`, ADR 0032) does the same in the
browser: a module worker holds the wasm module and one `ViewerDocument` (parsed once under
`Limits::default()`), and the page asks it for each tab; the files never leave the machine.

## Data formats

- `cwk json` / `parseToJson`: `{ header: { generation, generation_byte, kind }, text_frames:
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size } ],
  tokens: [ { position, kind, offset } ], sections, paragraphs } ], graphics: [ { offset,
  zone_id, objects: [ { bounds, kind, style, .. } ] } ], page, fonts, rulers, styles,
  pictures: [ … ] }`.
  `text` is a byte array on purpose (no lossy decoding). `summary: { title, category,
  description, author, version, keywords }` (bytes, or null). `spreadsheets: [ { zone_id,
  column_widths, row_heights, cells: [ { row, column, value, style, format, font } ] } ]` and `databases: [ { zone_id, fields: [ { name, kind, .. } ],
  records } ]`; values are tagged (`Number { value, raw }`, `Text`, `Formula { tokens, expr,
  text, cached }`, `Blank`, ..).
- Oracle CSV: libmwaw's `mwaw2csv` output; its header line is `Col1..N`, not field names.
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size, color },
  … ], paragraphs: [ { start, style_ref, ruler_id } ] } ], pictures, page, fonts, rulers,
  styles }`. Distances are in points as stored (ADR 0013).
  `text` is a byte array on purpose (no lossy decoding).
- Oracle files: libmwaw's UTF-8 text, one file per corpus file.

## Release builds

`make macos` cross-compiles a universal macOS `cwk` from Linux with cargo-zigbuild and Zig (no
Apple SDK: every dependency is pure Rust and links only `libSystem`); `make dist-linux` builds a
static musl binary. Both land in `target/dist/` with a tarball of the README and licences.
Tagged releases are also built and tested natively on macOS by
`.github/workflows/release.yml`. Details: [building.md](building.md), ADR 0020.

## Troubleshooting

- `cwk text` prints nothing: the document has no body frame (letterheads, drawings). `cwk info`
  lists the frames that were found; `cwk json` shows their text.
- Garbled accents: detection guessed wrong; force `--encoding mac-roman`, `windows-1252` or
  `shift-jis`.
- Garbled accents: try `--encoding windows-1252` (Windows files) or `shift-jis` (Japanese).
- `cwk pdf` prints `warning: picture N ... could not be decoded`: the PICT uses an opcode
  `oxideav-pict` rejects, or a QuickTime codec we do not decode (see
  `docs/format/pictures.md`); the PDF shows a grey frame there. `cwk images --format pict` keeps
  the original.
- Differential run fails with "no corpus": run `make corpus oracle` (needs `mwaw2text`, Debian
  package `libmwaw-tools`).

## Limits (v0.2)

- `plain_text` copies libmwaw: text that libmwaw draws into generated pictures (groups of
  frames on one page) is left out; `layout()` still has it.
- `cwk svg` wraps text with an estimated glyph width and one font size per frame; painting
  bitmaps, spreadsheet and chart frames are placeholders.
- 7 corpus pictures do not decode to PNG (an `oxideav-pict` bug, written as `.pct`); EPS is
  exported as-is, not rasterised.
- Robustness: `make check` runs a deterministic mutation test; `make fuzz` runs cargo-fuzz
  (nightly). See [fuzzing.md](fuzzing.md).
- Page-number, date and time fields print nothing in plain text (as in libmwaw's text output);
  PDF and HTML show page numbers in headers, footers and flowing text (filled in after
  pagination, ADR 0027) and the conversion date and time (ADR 0024). Footnotes sit at the
  bottom of their mark's page in PDF and HTML.
- Spreadsheet cell formats (currency, percent, date, time) are applied in CSV, PDF and HTML
  (`Cell::shown_text`); `cwk text` writes libmwaw's spelling. Formulas are decoded but not evaluated; the saved result is shown. Database
  layouts, summaries and the stored record order are not used.
- Painting bitmaps and embedded EPS are not extracted yet; 7 corpus pictures do not decode to
  PNG (written as `.pct`).
- PDF pages use the stored page setup, fonts, colours and rulers; frames, shapes and pictures
  are placed by `Document::layout()` (hooks 7–9). Inline graphics (graphic tokens) sit in
  their text line at the token's position, sized by their zone's object bounds
  (`build/inline_objects.rs`, text boxes inside them included); gradient fills are real PDF
  shadings and SVG gradients, lines get their arrow heads, spreadsheet cells their fills and
  stored column widths. `cwk html`, WASM and downloads keep full-resolution pictures; only the
  viewer's on-screen document tab shrinks them to 2 pixels per frame point (`HtmlImages`), and
  each picture is decoded once per layout. A body shown in linked frames flows line by line, so a
  paragraph taller than its frame continues in the next; when AppleWorks saved the body's
  column layout (`TextFrame.stored_columns`), each page column starts at the character it
  saved (ADR 0029: 1,355 of 1,360 private page counts as stored). Lines advance by QuickDraw's
  whole-point font metrics (classic Mac families: measured Mac OS 9 values; other fonts:
  Liberation's rounded), single-flow bodies fill their section columns, and text wraps around
  page objects by their bounding boxes (ADR 0023). Table cells show unformatted
  numbers (no cell formats). CJK text is drawn as boxes (no CJK font bundled).
- `cwk html` shows the same pages; it uses the browser's fonts (Liberation or the
  metric-compatible Times New Roman / Arial / Courier New), so widths can differ slightly
  where neither is installed. Copied text has one line per styled segment.
- Tokens (footnotes, mail-merge fields, page numbers), paragraph rulers, font names, styles,
  charts are not decoded yet (see roadmap).
- Page setup, font names, colours, paragraph rulers and named styles are decoded (ADR 0013);
  character styles (`CHAR`) and list levels are not.
