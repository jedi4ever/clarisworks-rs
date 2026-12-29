# Roadmap

Each version is gated by `make check` plus the differential baseline. Rows are marked with the
version that turned them green.

| Version | Scope | Gate | State |
|---|---|---|---|
| 0.1 | header, text frames, character runs, encodings, CLI, WASM build, differential + coverage tooling | 144/154 WP bodies match libmwaw | done |
| 0.2 | token block: footnotes, mail-merge fields, page-number/date fields as model nodes; footnote text attached; encoding detection | the 6 word-processing files listed as "Differs" (footnotes, merge fields, inline graphics) match | done (0 WP files differ, 165 matches) |
| 0.3 | DocHeader/DocInfo (page size, margins, header/footer ids), font-name table (FNTM and v4–6 style font names), paragraph rulers (alignment, indents, tabs) | DOCX/HTML export of body with styles | planned |
| 0.2 | token block: footnotes, mail-merge fields, page-number/date fields as model nodes; footnote text attached | all word-processing files match | done |
| 0.3 | DocHeader/DocInfo (page size, margins, header/footer ids), font-name table (FNTM and v4–6 style font names), paragraph rulers (alignment, indents, tabs), colours, named styles | 341/345 page setups match libmwaw (`reports/pages.md`); 2876/2876 paragraph-run lists; DOCX/HTML export still to do | model done |
| 0.4 | graphics groups (`GroupDef`): frame boxes, z-order, page anchoring; place text boxes, headers, footers (by tag scan, ADR 0014) | "Contained" files become "Match" | done (287/346 with tokens and tables) |
| 0.5 | spreadsheets (CTAB/COLM/CHNK cells, formulas v1–6) and databases (field directory, records), `cwk table` | CSV equal to libmwaw `mwaw2csv`: 90 of 92 tables | done |
| 0.1 | pictures: embedded PICT + preview, `cwk images` to PNG/PICT | 142/143 libmwaw pictures found | done |
| 0.1 | QuickTime pictures: `$8200` images and `QTIM` records (`Picture::quicktime`), JPEG via `zune-jpeg` into PDF/HTML/`.jpg` (ADR 0021) | private set: 46/46 JPEG and 125/125 TIFF decode; `page-1-blank` 12 → 0 | done |
| 0.1 | painting bitmaps to PNG (`Document.bitmaps`), embedded EPS (`Document.postscript`), fuzzing | 0 libmwaw pictures missed; contact sheet checked | done |
| 0.6 | drawings to SVG (shapes, polygons, styles) | contact sheet against saved previews | done (`cwk svg`) |
| 0.7 | v4–6 formulas, charts, AW6 presentations | test files generated in ClarisWorks 5 (Infinite Mac) | planned |
| 0.1 | graphics fills: gradients (built-in and document lists), arrow heads, spreadsheet cell fills and column widths, text boxes in inline groups; HTML pictures at frame size | private visual 1128 → 1132 of 1364; 1348's HTML 61.7 → 3.1 MB | done |
| 0.1 | HTML rendering: `write_html`/`render_html`, `cwk html`, `renderHtml`, the document tab of `cwk serve` (ADR 0018) | 349/349 corpus files render; 12 match their PDF by eye | done |
| 0.1 | Links and bookmarks (`Document.marks`): PDF link annotations, named destinations and outline (else headings); HTML and Markdown links; Markdown pictures in place; markdown tab with pictures and `.zip` download (ADR 0028) | 49 public files: 53 bookmarks, 24 URL links, 54 in-document links; differential unchanged | done |
| 0.1 | Page breaks as AppleWorks saved them (`TextFrame.stored_columns`, ADR 0029) | private page counts equal to the stored count 1,202 → 1,355 of 1,360, visual 1,210 → 1,222; public 149 → 153 of 154 | done |
| 0.1 | Remaining rendering gaps (ADR 0030): tiled two-colour fill / line patterns, shape rotation, wallpaper mean colours, QuickTime `'PDF '` pictures as vector pages, table cell wrap and clipping, condense / extend spacing, double underline, outline, shadow | private visual 1210 → 1220 of 1364, stored page count 1202 → 1213 of 1360; public 41 / 41; differential unchanged | done |
| 0.1 | Markdown export: `markdown_writer`, `cwk md`, `renderMarkdown`, markdown tab (ADR 0026) | 349/349 corpus files parse as CommonMark + GFM with no markup lost or leaked; 1367/1367 private documents | done |
| 0.1 | static web viewer without a server: `web/` (ADR 0032), the parser as WebAssembly in a worker, the tabs and keys of `cwk serve` | letter, spreadsheet, databases, drawing, painting, Japanese files, 38-file folder and a 100 MB file checked in headless Chromium; `node --test` in `make check` | done |
| 0.1 | web viewer in the CLI: `cwk serve` (ADR 0019), replaced the Python viewer (removed) | security rules of the Python viewer kept (tests), corpus browsed: index, letter, spreadsheet, drawing, AW6 preview, PDF | done |
| 0.1 | PDF rendering: `clarisworks-render`, `cwk pdf`, `renderPdf`; reading-order layer (`FlowDoc`), hooks for page setup, fonts, rulers, frames, tables, bitmaps (ADR 0016); frames, shapes and pictures from `Document::layout()` | 349/349 corpus files render and open in poppler | done |
| 0.1 | PDF line heights from QuickDraw's whole-point metrics, section columns, text wrap around page objects (ADR 0023) | private visual 1128 → 1199 of 1364, stored page count matched 1010 → 1173 of 1360 | done |
| 0.1 | libmwaw parity: document summary, spreadsheet cell formats / fonts / column widths / row heights, list labels, date and time fields ([libmwaw-parity.md](../learnings/libmwaw-parity.md), ADR 0024) | text 287 → 298 of 346; tables 90 of 92; summary 281 / 132 and lists 15 / 9 files as libmwaw; private visual 1128 → 1131 of 1364 | done |
| 0.8 | real text metrics in SVG; frames wrapping text | visual diff against saved previews | planned |
| 0.7 | v4–6 formulas, charts, AW6 presentations, encoding detection | test files generated in ClarisWorks 5 (Infinite Mac) | planned |

Supporting work:

- Generate single-feature test files with the original ClarisWorks 5 (Infinite Mac) to name
  the fields that `reports/coverage.md` lists as unknown.
- Fuzz the parser: done (`make fuzz`, `docs/fuzzing.md`); rerun after each new structure.
- Fuzz the parser (`cargo fuzz`) once the zone walk lands.
- PDF: page setup, fonts, colours, rulers, tokens, tables and bitmaps are wired (done);
  the frame hooks (`body_frames`, `flows_after_body`, `placed_items`) wait for the graphics
  layout ([pdf-rendering.md](pdf-rendering.md)). Footnotes at the page bottom, tab leaders, page
  numbers in flowing text and superscript/subscript: done (ADR 0027). Still open: cell text
  wrap in tables; an optional CJK font feature (cell number formats: done).
- Markdown uses the zone reading order directly (ADR 0026), with ruler list labels and the
  document summary title and author. Reuse the reading-order layer
  (`clarisworks_render::build::reading_order`) for HTML
  and Markdown export; move it into its own crate when a second back end needs it.
