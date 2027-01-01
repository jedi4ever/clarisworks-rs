# Architecture decision records

| # | Decision | Status |
|---|---|---|
| 0001 | [Record architecture decisions](0001-record-architecture-decisions.md) | accepted |
| 0002 | [A clean parser of our own, not a port of libmwaw](0002-clean-parser-not-a-port.md) | accepted |
| 0003 | [libmwaw output is the test oracle](0003-libmwaw-as-differential-oracle.md) | accepted |
| 0004 | [The sample corpus is fetched, not committed](0004-corpus-fetched-not-committed.md) | accepted |
| 0005 | [Find text frames by scanning DSET tags](0005-find-zones-by-scanning-dset-tags.md) | accepted |
| 0006 | [License: MIT OR Apache-2.0](0006-license-mit-or-apache.md) | superseded by 0048 |
| 0007 | [Text encoding is chosen by the caller](0007-encoding-chosen-by-caller.md) | accepted |
| 0008 | [PICT decoding lives in the CLI, using oxideav-pict](0008-pict-decoding-in-the-cli.md) | accepted |
| 0009 | [Text tokens are model nodes; plain text follows libmwaw's reading order](0009-text-tokens-as-model-nodes.md) | accepted |
| 0010 | [Detect the encoding from the text bytes; `auto` is the default](0010-encoding-detection-from-text-bytes.md) | accepted |
| 0011 | [Spreadsheet cells keep raw bytes, a decoded formula and the saved result](0011-spreadsheet-cells-and-formulas.md) | accepted |
| 0012 | [Databases: field directory plus records from the cell table](0012-databases-fields-and-records.md) | accepted |
| 0013 | [Styles and page setup: stored values, rulers by id](0013-styles-and-page-setup-model.md) | accepted |
| 0014 | [Graphics zones, the zone graph and libmwaw's reading order](0014-graphics-zones-and-reading-order.md) | accepted |
| 0015 | [Painting bitmaps, embedded EPS and fuzzing](0015-bitmaps-eps-and-fuzzing.md) | accepted |
| 0016 | [PDF rendering: krilla, bundled Liberation fonts (OFL 1.1 exception, 4.2 MB), our own layout model](0016-pdf-rendering.md) | accepted |
| 0017 | [Resource limits, a Kaitai spec, optional supply-chain gates](0017-resource-limits-spec-and-supply-chain-gates.md) | accepted |
| 0018 | [HTML as a second writer of the layout model](0018-html-as-a-second-writer.md) | accepted |
| 0019 | [`cwk serve`: the web viewer in the CLI, on a small hand-written HTTP server; retire `tools/viewer` after deployment](0019-cwk-serve-web-viewer.md) | accepted |
| 0020 | [macOS builds: cross-compile with cargo-zigbuild, native CI on tags](0020-macos-builds.md) | accepted |
| 0021 | [QuickTime pictures: JPEG with zune-jpeg, TIFF with our own baseline decoder](0021-jpeg-and-tiff-decoders.md) | accepted |
| 0022 | [`cwk serve`: one static script for keyboard navigation on the viewer pages](0022-cwk-serve-keyboard-script.md) | accepted |
| 0023 | [Line heights from QuickDraw's whole-point font metrics; section columns and text wrap in the PDF layout](0023-quickdraw-line-heights-columns-and-wrap.md) | accepted |
| 0024 | [Date and time fields show the moment of conversion; the clock is a render option](0024-date-time-fields-show-the-conversion-moment.md) | accepted |
| 0026 | [Markdown as a reading-order writer (`cwk md`, `renderMarkdown`)](0026-markdown-reading-order-writer.md) | accepted |
| 0027 | [Page fields filled after pagination, footnotes at the page bottom, script runs](0027-page-fields-footnotes-and-script-runs.md) | accepted |
| 0028 | [Links and bookmarks in every writer; Markdown pictures in place; the markdown tab with pictures](0028-links-bookmarks-and-markdown-pictures.md) | accepted |
| 0029 | [Page breaks from the column layout AppleWorks saved](0029-page-breaks-from-the-saved-column-layout.md) | accepted |
| 0030 | [Patterns, rotation, PDF pictures, cell wrap and extra faces in the renderer](0030-patterns-rotation-pdf-pictures-cell-wrap-and-faces.md) | accepted |
| 0031 | [AppleWorks itself as the page oracle: Mac OS 9 in QEMU, printing to PostScript](0031-appleworks-print-ground-truth-in-an-emulator.md) | accepted |
| 0032 | [A static, client-side web viewer: one page, a module worker, the wasm module](0032-static-client-side-web-viewer.md) | accepted |
| 0033 | [Conventional CLI help from a hand-written help module, not clap](0033-cli-help.md) | accepted |
| 0035 | [Rename `clarisworks-pdf` to `clarisworks-render`](0035-rename-pdf-crate-to-render.md) | accepted |
| 0036 | [SDK documentation: every public item documented, guide examples compiled](0036-sdk-docs-missing-docs-and-compiled-examples.md) | accepted |
| 0037 | [Library API shape: one root call per format, PNG and SVG in the render crate](0037-library-api-shape.md) | accepted |
| 0038 | [A natural flow for library users: `open`, methods on `Document`, a `Converter`](0038-natural-library-flow.md) | accepted |
| 0039 | [Print on the print record's paper, lay out on the DocHeader page](0039-paper-from-the-print-record.md) | accepted |
| 0040 | [Text laid out as AppleWorks prints it: whole-point glyph advances, no textless pages past the stored count, print-time dates](0040-text-laid-out-as-appleworks-prints-it.md) | accepted |
| 0041 | [A drawing prints its page grid, each page a cell of the canvas](0041-drawing-page-grid.md) | accepted |
| 0042 | [Print a spreadsheet the way its saved print settings say](0042-print-spreadsheets-with-their-saved-settings.md) | accepted |
| 0043 | [Desktop app: Tauri around the static viewer](0043-desktop-app-tauri-around-the-static-viewer.md) | accepted |
| 0044 | [Print databases in their current layout](0044-print-databases-in-their-current-layout.md) | accepted |
| 0045 | [Spreadsheet frames, charts, page edges and turned pictures print as AppleWorks prints them](0045-spreadsheet-frames-charts-and-turned-pictures.md) | accepted |
| 0046 | [Mac font metrics measured in the emulator](0046-mac-font-metrics-measured-in-the-emulator.md) | accepted |
| 0047 | [QuickTime 'PDF ' pictures drawn as pixels with hayro outside the PDF](0047-pdf-pictures-rasterized-with-hayro.md) | accepted |
| 0048 | [MIT licence only](0048-mit-licence-only.md) | accepted |
| 0049 | [One drawing for every page writer: PDF as the reference, HTML and SVG measured against it](0049-one-drawing-for-every-page-writer.md) | accepted |
| 0050 | [GitHub Pages viewer and embedding](0050-github-pages-viewer-and-embedding.md) | accepted |
| 0051 | [Charts drawn from their charted cells as AppleWorks prints them](0051-charts-drawn-from-their-cells.md) | accepted |
| 0052 | [Character styles, style inheritance, record pictures, AppleWorks 6 tables and section headers](0052-character-styles-and-record-pictures.md) | accepted |
| 0053 | [Browser end-to-end tests in Rust over WebDriver](0053-browser-e2e-tests-over-webdriver.md) | accepted |
| 0054 | [Code coverage measured per crate and gated against a baseline](0054-code-coverage-gate.md) | accepted |
| 0055 | [Install script and self-update](0055-install-script-and-self-update.md) | accepted |
| 0056 | [Libmwaw quirks are an explicit, reviewed allowlist in the differential](0056-libmwaw-quirks-allowlist.md) | accepted |
| 0057 | [Line spacing as AppleWorks prints it](0057-line-spacing-as-appleworks-prints-it.md) | accepted |
| 0058 | [Docker image and Homebrew tap](0058-docker-image-and-homebrew-tap.md) | accepted |
| 0059 | [Presentations: one page per slide, the master underneath](0059-presentations.md) | accepted |
| 0060 | [Page grid, info pane and page in the URL](0060-page-grid-info-pane-and-page-in-the-url.md) | accepted |
| 0061 | [Word-processing layout as AppleWorks prints it: wrap, inline graphics, stale columns](0061-word-processing-layout-as-appleworks-prints-it.md) | accepted |
| 0062 | [Spreadsheets printed closer to AppleWorks: spill across pages, headers, hairlines](0062-spreadsheets-printed-closer-to-appleworks.md) | accepted |
| 0063 | [Database field fonts and clipping as AppleWorks prints them](0063-database-field-fonts-and-clipping.md) | accepted |
| 0064 | [Irregular text wrap follows the shape's outline](0064-irregular-text-wrap-follows-the-outline.md) | accepted |
| 0065 | [`cwk serve` gets the page grid and info pane](0065-cwk-serve-gets-the-page-grid-and-info-pane.md) | accepted |
| 0066 | [Code coverage leaves out the browser-test crate and all wasm-bindgen glue](0066-code-coverage-leaves-out-e2e-and-all-wasm-glue.md) | accepted |
| 0067 | [Text frames wrap only in documents with linked frames; thick lines keep a point more](0067-text-frames-wrap-in-documents-with-linked-frames.md) | accepted; rule 1 replaced by 0069 |
| 0068 | [Database headers, picture text, paint frames and value sizes as AppleWorks prints them](0068-database-headers-picture-text-and-paint-frames.md) | accepted |
| 0069 | [Chain overflow prints nothing; text frames wrap when their zone is linkable](0069-chain-overflow-and-linkable-frames.md) | accepted |
| 0070 | [Face line heights, sheet heading labels, page clip and sheet pictograms as AppleWorks prints them](0070-face-line-heights-sheet-headings-and-page-clip.md) | accepted |
| 0072 | [`cwk info` names the creator, platform and PRONOM id; small gaps from the survey](0072-info-origin-pronom-and-survey-gaps.md) | accepted |
| 0073 | [Clip-art libraries: read `CWLi` files, print them as a contact sheet](0073-clip-art-libraries.md) | accepted |
| 0074 | [Hanging-indent tab stops, re-flowed stale columns, missing fonts, page numbering and table cell text as AppleWorks prints them; words a clip hides not counted](0074-hanging-indent-tabs-stale-columns-missing-fonts-and-page-numbering.md) | accepted |
| 0075 | [Sheets, databases and AppleWorks 6 tables: whole-point objects, cell and box details, hanging-indent tabs, table text order](0075-sheets-databases-and-aw6-tables-as-appleworks-prints-them.md) | accepted |
| 0077 | [Drawn objects on QuickDraw's whole points; patterns, masters and text-box fills](0077-drawn-objects-on-whole-points.md) | accepted |
| 0078 | [Word and Excel export: our own DOCX writer (the `docx-rs` spike failed two of five cases), `rust_xlsxwriter`, OnlyOffice as the oracle](0078-word-and-excel-export.md) | accepted |
