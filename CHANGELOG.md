# Changelog

## 1.3.1 (2027-01-01)

- One *download ▾* menu in the top bar of every tab, in the web viewer, the desktop app and
  `cwk serve` alike: PDF, Word (.docx), Excel (.xlsx), HTML, Markdown, plain text and JSON,
  same labels and order in both viewers. Word and Excel were only on the PDF tab before.
  Excel is greyed out, with the reason, for a document without a spreadsheet or database.
  `d` now opens the menu on what the tab shows (`d` `Enter` saves it, as `d` alone did);
  arrows move, `Esc` closes. Embed mode shows the menu too. `cwk serve` gains `/text` and
  `/json?download=1`; the PDF tab's Word/Excel links moved into the menu.

## 1.3.0 (2027-01-01)

- Word and Excel export (ADR 0078, `docs/office-export.md`): `cwk docx` and `cwk xlsx`, the
  new library crate `clarisworks-office`, DOCX/XLSX downloads in the web viewer, the desktop
  app and `cwk serve`. Word processing becomes a flowing Word document (rulers, styles,
  columns, header and footer with page fields, footnotes, pictures, frames and shapes at
  their page positions, lines spread to our layout's widths); drawings, presentations,
  spreadsheets, paintings and libraries one Word page per page with every object in place;
  databases a table. XLSX: every spreadsheet and database with typed values, number formats,
  fonts, borders, fills, sizes, and formulas translated to Excel where they mean the same
  (public corpus: 6,209 of 6,345). Our own DOCX writer after a five-case spike showed
  `docx-rs` cannot write text boxes or shapes (`spikes/005-docx-rs`). Checked with
  OnlyOffice renders (headless, no network, a test tool only) scored against our PDF and
  AppleWorks's print: `make office-compare`, with a side-by-side gallery.
- DOCX export no longer loses or hides text (ADR 0078 addendum): letterheads inside a
  letter's body frame stay (`Letter Referral`'s spaced "COMPANY NAME" was dropped because the
  body mentions "[COMPANY]"); sheet cells whose text runs over empty neighbours sit in their
  own cell merged with them, so `Invoice`'s addresses no longer wrap and clip and its
  "Extended" heading no longer lands at the far left; fills painted under a sheet go behind
  it; headers and footers only the body's sections name are kept and placed where our PDF
  prints them. Public corpus, DOCX against our PDF: spreadsheets 0.061 → 0.044 layout, 0.792
  → 0.998 words; word processing 0.241 → 0.232; drawings 0.034 → 0.030; no document worse
  against our PDF.
  New `tools/office/text_loss.py` lists words missing from or hidden in the OnlyOffice render
  (documents with missing words 60 → 25, with hidden words 51 → 30).
- `cwk` now compresses PDF and PNG output with zlib-rs (the `zip` crate `rust_xlsxwriter`
  needs switches `flate2`'s backend for the whole binary): the same pixels and pages, other
  bytes (the golden PNG was re-blessed).

## 1.2.1 (2026-12-31)

- History up to the 23:15 merge (release 1.2.0, drawn objects on whole points), scores re-measured on merged `main` (`879f61b`; drawings layout 0.051 → 0.045, private 0.053 → 0.052), README checks table; timelapse (93 s) and progress chart re-rendered, the chart's time axis every six hours so its labels no longer overlap.

- Drawn objects print where AppleWorks prints them (ADR 0077): on QuickDraw's whole points
  (edges, line ends, vertices and group offsets truncated; the pen hung half a point up and
  left for odd widths), lines as the area their square pen sweeps, rounded-rectangle borders
  at the radius less half the pen, pattern tiles starting at the shape's corner over their
  background colour (no seams showing the page through), a drawing's master page once per
  page, and word-processing text boxes with their fill and border. Proven with synthetic
  documents the emulator made and printed (`tools/emulator/draw_style_specs.py`; the
  wrap-shapes AppleScript job sets any property by its term). Public: 218 documents change, 8
  better, 1 worse (`Income Statement`, explained in the ADR); drawings' layout 0.0595 → 0.0541
  over the changed ones; private word processing 0.0569 → 0.0544 (599 of 800 changed, none
  worse).

## 1.2.0 (2026-12-31)

- History up to the 21:09 merge: the third evening in the timeline, releases 1.1.0 and 1.2.0, current scores re-measured on merged `main` (`e7576cb`), README checks table with the print scores; timelapse (90 s) and progress chart re-rendered.

- Word-processing line breaks and page flow closer to AppleWorks 6's print (ADR 0074): a tab
  left of a hanging indent goes to the indent (not the next half inch); ClarisWorks 1–5 bodies
  whose saved columns hold another height than AppleWorks 6 gives their lines re-flow (inline
  graphics included); runs in fonts a Mac lacks (ClarisWorks 1–3 files) lay out as Geneva,
  with Geneva's measured advances; page numbers start at the document's "Start at page"
  (generations 5–6; `PageSetup::first_page_number`); AppleWorks 6 Insert Table cell text no
  longer prints a second time at the page's top-left corner. Public word processing: 151 of
  151 page counts (was 150; `DANSE.CWK` now prints its 3 pages, every word found), layout
  0.042 → 0.039, words 0.981 → 0.982; 13 public documents closer, none clearly worse.
  Private (800 AppleWorks 6 documents): layout 0.055 → 0.053, words 0.988 → 0.989, lines
  within half a point 93.5 % → 95.0 %, "one line more/less" jumps 253/158 → 116/66; 14
  closer, none worse.
- The print comparison no longer counts words AppleWorks draws under a clip that hides them
  inside the page (`tools/emulator/ps_clips.py`; a measurement change, not a renderer one):
  public drawings words 0.985 → 0.986, spreadsheets 0.993 → 0.997, `Newsletter 1` 0.803 →
  0.889; word processing unchanged. New `line_breaks.py` / `line_break_stats.py` list every
  line AppleWorks breaks at another word than we do.
- Spreadsheets, databases and AppleWorks 6 tables closer to AppleWorks's print (ADR 0075):
  database layout objects are drawn at whole points (truncated, as AppleWorks does), so
  `Medical CW2DBase`'s values and labels sit on AppleWorks's baselines; right-aligned cell text
  ends 2 points inside the cell; a spreadsheet's linked text boxes no longer continue their
  overflow on a later page, and bordered white boxes cover the cells behind them; a tab left of
  a paragraph's left indent stops at the indent (hanging-indent lists, all kinds); `cwk text`
  reads AppleWorks 6 tables row by row where they sit in the body. Public spreadsheets 0.049 →
  0.047 layout difference, databases 0.041 → 0.036; the differential matches 321 of 362 files
  (was 320).

## 1.1.0 (2026-12-31)

- History up to the 31 Dec 16:00 merge: the third afternoon in the timeline (CI fix, survey of other readers, survey gaps, chain overflow and linkable frames, underline line heights, clip-art libraries), current scores re-measured on merged `main`, 64 capabilities (Creator & PRONOM, Underline line heights; Charts moved to the Pictures column so no column passes 13 tiles); timelapse and progress chart re-rendered.

- Small gaps from the survey of other readers (ADR 0072). `make corpus` fetches a fourth
  source, LibreOffice's MPL-2.0 libmwaw import tests (16 ClarisWorks files pinned by commit and
  sha256, BinHex decoded to the data fork; libmwaw's own regression set and fuzzing seeds stay
  out until their licence is settled): the differential now covers 362 files (320 match
  libmwaw's text, was 306 of 346; tables 98 of 100, was 90 of 92). Dates and times in
  generation 1 and 4 databases print (they are unnormal 80-bit numbers; AppleWorks 6's print
  of both LibreOffice databases agrees, words 0.914 → 1.000). `cwk info` shows the version
  that saved the file, the version and platform (Mac `LOM!` / Windows `!MOL`) that created it
  and its PRONOM id, and the viewers' info pane shows "created by" and "PRONOM". AppleWorks 6
  presentations whose slide is wider than their portrait paper (a negative right margin) get
  their own page setup instead of `page: unknown`. Text in the Math font (Mac font 201 in
  ClarisWorks 1–3) reads as libmwaw reads it (`R` is ℝ), and the PDF draws such letters with
  the plain letter when the font has none. The differential compares libmwaw's two-digit CSV
  years within the century.
- Clip-art libraries (ADR 0073, `docs/format/libraries.md`): ClarisWorks 5 libraries (`CWLi`,
  File > Library), which no other tool reads, open like documents. `Document::library` lists
  the entries in palette order (name, kind, bounds, drawing object), `probe_kind` tells a
  library from a document, `Limits::max_library_entries` caps them. PDF, HTML, SVG and the
  viewers draw a contact sheet (every entry at its own size over its name); `cwk text` lists
  the names and the entries' text, `cwk info` the entries, `cwk images` writes one SVG per
  entry, Markdown is a gallery. All 54 public libraries (1,173 entries) open; `make corpus`
  now keeps them in `corpus/libraries/`.
- Survey of other ClarisWorks/AppleWorks readers (`docs/learnings/other-parsers.md`): 21
  inventory rows (about 30 projects, services and tools) with their licences and how each may be used; teacurran's parser,
  AbiWord's plugin, libmwaw, Siegfried, file and Tika run on the public corpus and 38 new public
  samples (LibreOffice's and libmwaw's test files, Info-Mac stationery, two AppleWorks 6
  presentations); ranked gaps (clip-art libraries `CWLi`, empty dates in generation 1 and 4
  databases, creating version and platform in `cwk info`, PRONOM ids); format facts checked
  (teacurran's "document type at 0x80" and 69-byte font records are wrong; Windows files write
  `LOM!` as `!MOL`). Scripts: `tools/other-parsers/` (oracle runner, word comparison, BinHex
  data fork).
- Word processing and spreadsheets as AppleWorks 6 prints them (ADR 0070): an underlined,
  outlined or shadowed run makes its line deeper (underline 1 point, outline 1, shadow 2,
  added up) and outline or shadow a point taller; spreadsheet headings drawn as AppleWorks
  draws them, labels centred by its widths; a word-processing page whose margins reach
  outside the printer's imageable area is cut to it (teacurran `alice_N%`); a printed
  spreadsheet no longer adds a page for its chart pictograms (`Lease vs Purchase`).

- History up to the 31 Dec 10:38 merge: the morning of 1.0.0 in the timeline (cwk serve grid, database fonts, irregular wrap, coverage, the release, drawing wrap, database leads), current scores, 61 capabilities (Database fonts, Text in pictures, Wrap around shapes, Release 1.0.0); timelapse and progress chart re-rendered, the chart's end labels on white with their leaders ending at the label.

- Text frames wrap as AppleWorks decides it (ADR 0069): a frame wraps round the wrap objects in
  front of it when its own text zone is linkable (made with Options > Frame Links on, bit
  0x04 of the zone's text type, now `TextFrame::linkable`), in every kind of document; plain
  frames run under the object, also in documents with linked frames and as word-processing
  text boxes (measured in the emulator: rectangles added over public frames, synthetic
  `wb_*` documents). Every public document renders as before.
- Print comparison: a page counts as printed scaled only when its PostScript says so (page
  clip larger than the sheet); words wholly below the printable area are left out, as
  AppleWorks draws a linked chain's overflow there under the frame's clip and none of it
  prints (`Newsletter 1` words 0.559 → 0.803, public drawings 0.982 → 0.985).
- Pictures: a QuickDraw `FontName` opcode whose name is longer than the opcode no longer
  takes the bytes of the opcodes after it as the font's name; it names no font.
- Browser tests: a file counts as opened only once its grid and info buttons work, and a
  click waits for its element to be enabled. The narrow-screen test clicked the info button
  while CI's runner was still opening the file (a disabled button, so nothing happened) and
  timed out waiting for the pane, which kept the Pages site from deploying.
- Release: the container image also gets a plain `X.Y.Z` tag (`ghcr.io/jedi4ever/clarisworks-rs:1.0.1`), next to `vX.Y.Z`, `X.Y` and `latest`.
- Text wrap in drawings as AppleWorks 6 prints it (ADR 0067). A text frame wraps round the
  wrap objects in front of it only in a document that has linked text frames, and there a
  linked chain of frames wraps too (it ran under them before); drawings without linked frames
  and spreadsheets print their frames' lines under such objects, as AppleWorks does
  (`Purchase Order` prints its shadowed title twice again). Around a line with irregular wrap
  text keeps half the pen plus a point right and below from pen 2 on, half the pen left and
  above; a line with regular wrap keeps half its pen sideways. A turned object in a
  ClarisWorks file wraps by its turned box. Measured in the emulator on synthetic AppleWorks 6
  documents (`tools/emulator/drawing_wrap_specs.py`) and on public drawings re-saved or given
  a wrap rectangle through AppleScript (`guest/resave-print-documents.applescript`,
  `guest/modify-print-documents.applescript`).
- Databases, pictures and paint frames print closer to AppleWorks (ADR 0068): a database
  prints the document's own header and footer at its margins, with the layout's records
  between them (`Dark Side`: 49 records a page as AppleWorks prints them); text that a
  QuickDraw picture draws prints as text (`Family and Friends List`'s notes, words 0 → all;
  such pictures, which the raster decoder rejected, now draw their shapes too); paint frames
  show their bitmap at one pixel a point, cut at the frame, instead of scaled down (the
  stationery's tool icons and letterhead logos); a generation 4–6 styled database value
  prints at its own size. Public prints: databases layout 0.045 → 0.041, words 0.993 →
  0.996; drawings 0.055 → 0.053; word processing 0.083 → 0.079; 61 documents better, none
  worse; the private set unchanged. Print records from other drivers, which the emulator's
  LaserWriter 8 replaces by its Letter defaults, are kept as the file stores them.

## 1.0.0 (2026-12-31)

- Viewers: Document Info fields keep the file's order (title, category, description, author, …) in every build; serde_json's `preserve_order` is now on in clarisworks-render itself, not only when the browser-test crate happened to be built with it.

- Databases print closer to AppleWorks (ADR 0063): a generation 2–3 database holding styled
  text values prints its field values in Helvetica 12 with the face carried from the value
  drawn before (`Medical CW2DBase`, AppleWorks's own print); a value longer than its box
  prints its further lines clipped at the box's bottom; each page is clipped to the print
  record's imageable area (a record with 0 dpi in one direction uses the other). Public
  databases against AppleWorks's prints: layout 0.148 → 0.045, words 0.956 → 0.993.

- Irregular text wrap follows the shape's outline, as AppleWorks 6 prints it (ADR 0064).
  Text wrapping irregularly round an oval, rounded rectangle, arc (its pie wedge) or polygon
  keeps out of the outline grown by half the pen; round a line it keeps out of the printed
  stroke. The gutter then grows that all round, above and below too. Rectangles, pictures,
  frames and rotated objects (unrotated) keep the regular box. A line whose stretches beside
  an outline take no word stays empty and the text goes on on the next grid line. Measured on
  30 synthetic documents AppleWorks made and printed in the emulator
  (`tools/emulator/wrap_shapes_specs.py`, `guest/wrap-shapes-documents.applescript`):
  layout 0.123 → 0.045, 18 better, none worse. Public and private scores are unchanged (2
  public files use irregular wrap, on a chart and a database layout; none in the private set).

- History up to the 31 Dec 03:18 merge: timeline rows for the viewer grid, spreadsheets as printed and text wrap; current scores; a "Text wrap" tile (57 capabilities); timelapse and progress chart re-rendered.

- `cwk serve`: the web viewer's page grid, info pane, pager and `?page=N` (ADR 0065). The file
  page gets *pages grid* (`g`: lazy page thumbnails with their numbers, click or `Enter` opens
  a page, arrows, `Home`, `End`, `PageUp`, `PageDown`, `Esc`), *info pane* (`i`: the web
  viewer's facts, a Media thumbnail of every picture linking to its `/asset` route, page
  thumbnails that jump), a pager (`n` / `p`) and the page in the address (`replaceState`,
  honoured on load, clamped with a notice, kept on the document and PDF tab links; without
  JavaScript the frame still opens at `#page-N`). Shared code: the web viewer's own modules
  (`web/src/lib`, compiled into the binary and served at `/assets/lib/`) driven by a small
  `/assets/pages.js`; the grid and pane CSS moves to `web/src/pages.css` (linked by the web
  viewer, inlined by serve); the facts move to `clarisworks_render::viewer_summary_json` /
  `viewer_info_json`, used by the wasm exports and serve alike. New read-only routes
  `/page.svg`, `/info.json`, `/media.json`; one layout per file version and encoding shared by
  them (4-document LRU). The viewer pages' CSP adds `connect-src 'self'` and `img-src blob:`.
  The `?` help lists the new keys. Fixed in both viewers: the info pane showed the text "null"
  above the page thumbnails.

- Web viewer: page grid, info pane and the page in the address (ADR 0060). Key `g` / *pages
  grid* shows every page (every slide of a presentation) as a thumbnail with its number; click
  or `Enter` opens it, arrows move, `Esc` or `g` goes back. Key `i` / *info pane* opens a side
  pane with the document's facts (kind, product, pages or slides, page size and margins,
  encoding, words, characters, fonts, pictures, tables, charts, movies, summary fields, file
  size), thumbnails of its pictures (open full size, download) and of its pages (jump). The
  document and PDF tabs get a pager (`n` / `p`); the current page is `?page=N` in the address
  (`history.replaceState`, so no history flood), a link with `page=N` opens that page,
  past the end it clamps with a notice. Embedding: the element's `page` attribute moves an open
  viewer, new `clarisworks:goto {page}` message and `element.goto(page)`. Thumbnails are drawn
  lazily from new `ViewerDocument` exports `pageCount`, `pageSvg` (one page as SVG, pictures
  shrunk to their frames) and `documentInfo`, which share one kept layout with the document
  tab; the HTML writer gives every page `id="page-N"` and `clarisworks_render::write_svg_page`
  writes one page with a picture mode. The desktop app gets it too (same `web/dist`);
  `cwk serve` only gets the page anchors.
- Spreadsheets printed closer to AppleWorks (ADR 0062, `docs/format/tables.md` "Print
  settings"): spilling cell text stops at the page's last column and goes on over the next
  column band's page; a spreadsheet's header and footer print inside the text area with the
  cells below the header; date fields print in the document's date format (Preferences > Text,
  `PageSetup::date_format`, every kind); cell borders and the print frame are hairlines and the
  headings raised grey buttons, as AppleWorks strokes them; a row may end 1 point above the
  bottom; a sheet without a print range prints to its last stored cell; printed times lose the
  hour's leading zero and codes 10–11 print as 12-hour times; objects of a print range are
  placed from its first cell (those outside it left out) and objects below the first page
  print at their place in the sheet; text boxes in spreadsheets print their border; paint
  frames inline in text print (the stationery databases' toolbar icons). The print comparison
  now counts a word AppleWorks draws again at the same place once and leaves out words wholly
  off the page (`tools/emulator/aw_words.py`). Numbers: `docs/learnings/print-comparison.md`.
- Word-processing layout as AppleWorks prints it (ADR 0061): text wraps around page objects
  with wrap set in the body too, on both sides of the object on one baseline, kept out by the
  object's pen and, sideways, its stored wrap gutter (`GraphicStyle::wrap_gutter`, byte 39 of
  a ClarisWorks 5 / AppleWorks 6 object record); an inline graphic is as tall as its zone's
  stored size, pen included; a body's saved column starts are dropped when their line counts
  no longer match its lines (files saved before AppleWorks 6 only); superscript and
  subscript lines (an empty one too) are a point
  taller than their shift; Geneva and Palatino at 36 and 48 pt are measured. New emulator
  generators `wrap_specs.py`, `inline_specs.py` (and their guest scripts). Public word
  processing 148 → 150 documents with AppleWorks's page count, layout 0.116 → 0.102, words
  0.979 → 0.981; baselines within half a point 56.0 % → 59.4 %.
- History brought up to the 30 Dec 20:51 merge: `docs/HISTORY.md` gains the second afternoon
  and evening in its timeline, an "Act 6: parity, then shipping" and current scores; the
  checklist grows to 56 capabilities (Mac font metrics, line spacing, install & packages,
  browser tests, code coverage; presentations moved under "Read the file"), all green; the
  timelapse (54 s, tiles a little shorter so 13 fit a column) and the progress chart (its
  time span and hour count now follow the data) are re-rendered.
- AppleWorks 6 presentations (ADR 0059, `docs/format/presentations.md`): `Document::presentation`
  reads the presentation zone and its slide lists (background and master zones, master slides,
  slides in show order with their names, notes pages); `Document::layout()` and every writer
  give one page per slide with the background underneath, clipped to the slide as AppleWorks
  prints it (its six templates: 15 pages for 15 slides); `RenderOptions::slide_notes` /
  `cwk pdf|html|svg --slide-notes` add each slide's notes page; `cwk text` writes slide by slide
  each slide's text boxes then its notes, word for word as libmwaw's `mwaw2text`; Markdown
  writes `## Slide N: name` per slide. Before, every frame of every slide, master slide and
  notes page landed on one page. No corpus file is a presentation: the evidence is
  AppleWorks's own templates (decoded on the emulator host, not committed) and synthetic
  documents AppleWorks 6 made in the emulator, driven by keys and mouse gestures over QMP
  (`tools/emulator/guest/make-slides.applescript`, `make_slides.py`, `slide_gui.py`;
  `make_docs.sh` gains `CWK_EMU_INPUT` for files the job reads).
- Docker image and Homebrew tap (ADR 0058, `docs/install.md`), published from the first `v*`
  tag: `ghcr.io/jedi4ever/clarisworks-rs` (`linux/amd64` + `linux/arm64`, the release's
  static `cwk` on distroless static, user 65532, `WORKDIR /data`, about 10 MB to download;
  `docker build -t cwk .` compiles it on Alpine instead), pushed by a new `docker` job with
  tags `vX.Y.Z`/`X.Y`/`latest`, BuildKit provenance + SBOM and a GitHub attestation;
  `cwk self-update` inside it says to `docker pull`. A `homebrew` job fills
  `packaging/homebrew/` templates (`scripts/homebrew_tap.py`, digests from `SHA256SUMS`) into
  `jedi4ever/homebrew-tap`: `brew install jedi4ever/tap/cwk` (macOS universal, Linux x86_64
  and aarch64) and `brew install --cask jedi4ever/tap/clarisworks-viewer` (Gatekeeper
  caveats); skipped with a notice without the `HOMEBREW_TAP_TOKEN` secret. Releases gain a
  static Linux aarch64 archive (`ubuntu-24.04-arm` runner; `make dist-linux` builds both
  with zigbuild), and every archive carries `hello.cwk` to try.
- Line spacing as AppleWorks prints it (ADR 0057, `docs/format/text-measure.md`): measured
  with 69 synthetic documents AppleWorks made through AppleScript (`spacing_specs.py`,
  `guest/spacing-documents.applescript`, raw `pSpa`/`pSpB`/`pSpA` records) and printed in the
  emulator; 3,618 printed line steps, all on the rule (`spacing_lines.py`, `spacing_fit.py`).
  A line `n` lines apart gets `floor((n − 1) × ascent)` more below its baseline (Arial 12 at
  1.5 lines: 19 pt, was 21); a fixed spacing is exact, three quarters above the baseline.
  Line spacing stored in inches (unit 1) is read as points, as the other length units.
  Baselines within half a point: synthetic documents 20.7 % → 96.9 %, public 55.7 % →
  56.0 %, private 89.9 % → 90.0 %; public drawings 0.059 → 0.056 layout.
  `print_batch.sh` keeps the documents a guest job saved with `CWK_EMU_KEEP_SAVED=1`.

- Install and update (ADR 0055, `docs/install.md`): `scripts/install.sh` installs the latest
  (or a pinned, `--version`) release for macOS or Linux x86_64 into `~/.local/bin` with
  `curl -fsSL https://raw.githubusercontent.com/jedi4ever/clarisworks-rs/main/scripts/install.sh | sh`,
  checking the archive against the release's `SHA256SUMS` (fails closed), HTTPS only,
  `--dry-run`, `--sudo` for the copy only, optional `gh attestation verify`. `cwk version`
  prints version, commit, build date (`SOURCE_DATE_EPOCH` or the commit date), target and
  features (`--json`). `cwk self-update` (alias `update`, `--check`) replaces the running
  binary with the latest release after the same check, and leaves package-manager copies to
  their manager; cargo feature `self-update` (ureq + rustls/ring, system roots), on by default
  for the CLI only. `release.yml` adds build provenance attestations. Works from the first
  `v*` release on.
- Spreadsheet and database text against libmwaw, judged by AppleWorks's prints
  (`docs/learnings/table-parity.md`, ADR 0056): division-by-zero results show `#DIV/0!` as
  AppleWorks prints them, centred in a general cell (was `#ERROR!`, left; in every writer); multimedia fields' picture ids are
  no longer written as text, Markdown or CSV; plain text spells database checkboxes
  `true`/`false` as libmwaw's text does. The other 36 differences are libmwaw's (zero formula
  results dropped, flag-word values and empty-text results, L17/L18 new in
  `upstream-issues.md`): `make differential` now reports raw and adjusted counts from a
  reviewed allowlist with pinned differences (`reports/libmwaw-quirks.tsv`); text 298 → 306
  raw, 342 adjusted of 346; CSV 90 raw, 92 adjusted of 92. The libmwaw parity table marks cell
  borders, fills, arrows and gradients done (51 done, 4 ours better, 1 partial, 2 missing, 7
  n/a).
- Browser end-to-end tests (ADR 0053, `docs/testing.md`): `crates/e2e` drives headless
  Chrome through chromedriver (WebDriver, thirtyfour) against `web/dist` served over HTTPS
  under `/clarisworks-rs/` by the tests themselves: landing page, *try a sample*, all eight
  tabs, the keyboard help (each way to close it), the file input, `?src=` (CORS, no CORS,
  `http:` refused), `embed=1`, `<clarisworks-viewer>` with postMessage, downloads, `cwk serve`,
  no console errors; the wasm exports run in Chrome with wasm-bindgen-test. `make e2e`
  (needs `CHROME`/`CHROMEDRIVER`, opt-in with `CWK_E2E=1`, so `make check` needs no
  browser); in CI the Pages deploy waits for them. `scripts/build-web.sh` honours
  `CARGO_TARGET_DIR`.
- Code coverage (ADR 0054, `docs/testing.md`): `make code-coverage` measures lines and regions
  per crate with cargo-llvm-cov and fails when a crate drops below
  `reports/code-coverage-baseline.txt`; CI runs it after a merge to main. New tests raise line
  coverage of `clarisworks` from 95.6 % to 98.9 % and of `clarisworks-render` from 93.4 % to
  98.3 % (PDF tables, images and text faces checked as drawn pixels, picture files, Markdown
  media, chart variants, AppleWorks 6 tables, formulas, damaged cell tables, encodings). The
  unused `build::frame_block` is gone.
- Web viewer: the keyboard help closes again (close link, Esc, `?`, backdrop); it was
  opened with a `#help` link whose `:target` style stayed on after closing.
- Mac font metrics measured in the emulator (ADR 0046, `docs/format/text-measure.md`):
  AppleWorks itself makes synthetic documents (every Mac Roman character per font, size and
  style; `tools/emulator/metrics_specs.py`, `guest/metrics-documents.applescript`) and prints
  them; `glyph_advances.py` and `metrics_table.py` turn the prints into a 110 KB table of
  whole-point advances and line heights (`fonts/mac_metrics/measured.bin`: numbers only, no
  font data) for Times New Roman, Arial, Times, Helvetica (6–36 pt) and eight more families
  (9–24 pt). Line breaking, alignment and the drawn glyph spacing use it; other fonts and sizes
  keep the rounded Liberation widths. A paragraph's last line is as tall as the style of its
  return needs. A lone text box that AppleWorks saved with one line per paragraph widens a
  little to keep them so (titles a few points wider than their box). AppleWorks's prints,
  against main 182f435: private layout difference 0.076 → 0.060 (words 0.980), lines within
  half a point of AppleWorks's 79.9 % → 89.9 % (6 points or more off 11.6 % → 4.5 %); public
  word processing 0.136 → 0.124, drawings 0.063 → 0.059, databases 0.160 → 0.154 (words equal
  or better per kind).
- Charts are drawn (ADR 0051, `docs/format/charts.md`): bar, stacked bar, line, X-Y scatter
  and pie plots (pictograms as bars) from the charted cells, with the stored axis scale or
  AppleWorks's automatic one, value labels in the cells' number format, series colours and
  patterns, 3D bars and tilted pies, bar and box shadows, grid lines, axis titles, title and
  legend; the same items in PDF, HTML and SVG. The chart parser reads the block as a list
  (836-byte header, 206-byte records) and exposes `ChartAxis`, `ChartSeries`, `ChartText`.
  Spreadsheets with a saved print range leave out drawn objects right of it, as AppleWorks
  does. Public chart documents: layout and words better in all 11, none worse.
- Character styles and the rest of the style zone (ADR 0052, `docs/format/character-styles.md`):
  style definitions name the style they are based on (`StyleDef::parent_id`;
  `StyleSheet::chain`, `inherited_name`, `inherited_char_style`, cycle and depth limits);
  `CHAR` records are `CharStyle` (font, face, size, colour, the mask of what the style sets,
  reference count, free slots) in `StyleSheet::characters`; `KSEN` records in
  `StyleSheet::ksen`; character runs keep their style (`CharRun::style`). Runs print their own
  values (9,766 of 9,785 public runs equal their style); a run font outside the font table
  comes from the style chain.
- Zapf Dingbats and Wingdings runs decode with their own tables (Apple's `DINGBATS.TXT`, the
  Unicode Wingdings equivalents), and the PDF/HTML text now decodes Symbol and dingbat runs per
  font as plain text does.
- Database record pictures (`DataPict`): `Database::record_pictures`, four padded PICTs the
  picture scan missed are now extracted, and multimedia fields draw their picture in layouts;
  ids count from 1 (libmwaw is one off, upstream L16).
- Headers and footers follow the body's sections: title pages print none, each section uses its
  own header and footer zones (left-page zones on even pages), and a word-processing header or
  footer prints in a box as tall as its stored page box at the top / bottom of the text area.
  24 public documents name their header or footer only there; their running text now prints.
- AppleWorks 6 tables (`Document::aw6_tables`, `docs/format/aw6-tables.md`): decoded from
  synthetic documents made by AppleWorks 6 in the emulator (`tools/emulator/make_docs.sh`,
  `guest/make-tables.applescript`, `make_tables.py`) and drawn inline: fills, border lines,
  cell text.
- libmwaw parity table: 47 done, 2 partial, 2 missing (was 40 / 5 / 5). Prints: public word
  processing layout 0.136 → 0.131, words 0.976 → 0.978 (14 better, none worse); private
  layout 0.076 → 0.074, words 0.980 → 0.987.

- History data moved out of the code into `docs/history/*.toml` (capabilities, captions,
  measurements); the README Status table is the timelapse's capability checklist, generated
  from it (`make history-readme`, checked by `make check`).
- Web viewer: a "View on GitHub" corner ribbon links back to the repository (smaller in
  `embed=1` mode and on narrow screens, hidden when printing).
- HTML and SVG draw the PDF's pages (ADR 0049): glyphs spread to the laid-out width,
  Reduce or Enlarge as the scaled sheet, one-pixel hairlines, the PDF's underline metrics;
  `cwk svg` / `render_svg` / WASM `renderSvg` write the laid-out pages (text, tables, headers,
  pictures, patterns) instead of an object view. `make writer-parity` compares our HTML and
  SVG pages with our PDF pages (public SVG layout mean 0.41 → 0.027, HTML 0.044 → 0.032).
- The static viewer goes on GitHub Pages and can be embedded (ADR 0050,
  `docs/embedding.md`): `.github/workflows/web.yml` builds `web/dist` and deploys it to
  <https://jedi4ever.github.io/clarisworks-rs/> after each merge to `main` that touches it
  (no longer on tags; never on branch pushes or pull requests). The landing state is a drop
  zone (what the files are, *choose a file…*, *try a sample*, "the file never leaves your
  browser", links to the repository and releases), light and dark. *Try a sample* opens
  `sample.cwk`, a synthetic document made by the test builder (`fixture_test.rs`). New URL
  parameters: `?src=` (an `https:` file, fetched without credentials or referrer, 512 MiB
  cap, a clear message when the host sends no CORS header), `view=`, `page=` (PDF view) and
  `embed=1` (minimal chrome with *open in full viewer* and *download*). In an iframe the
  viewer takes files over postMessage (`clarisworks:open`, shape checked exactly) and
  answers only `{kind, pages}`. `web/src/embed.js` defines `<clarisworks-viewer src view
  height>`; files opened from `?src=` get a *share / embed* panel. The meta CSP gains
  `connect-src https:`; the desktop app keeps no network access.

- Release builds use whole-program LTO, one codegen unit and stripped symbols
  (`[profile.release]`): the Linux `cwk` binary goes from 22.0 MB to 15.9 MB with conversions
  no slower.

- `docs/HISTORY.md` opens with a timelapse (`docs/media/timelapse.gif`, MP4 and poster PNG):
  50 capabilities going from grey to amber to green at the merge that landed them, the
  libmwaw parity table's 65 rows at each of its commits, and the four rulers' numbers, from
  29 Dec 09:30 to 30 Dec 11:25. `make history-timelapse` renders it
  (`tools/history/timelapse.py`, matplotlib + ffmpeg); the measurement series moved to
  `tools/history/data.py`, shared with the progress chart.
- QuickTime `'PDF '` pictures are drawn as pixels outside the PDF (ADR 0047): page 1 of the
  stored PDF rendered with `hayro` 0.10 (pure Rust, MIT OR Apache-2.0), honouring `/Rotate`
  and the crop box, in HTML (300 dpi, or two pixels per frame point in the viewer's screen
  mode), Markdown media, SVG and `cwk images --format png`; they were a blank grey box. At
  most 40 Mpx; a document that does not draw keeps the grey stand-in. `cwk images` without
  `--format` and the viewers' downloads still write the stored `.pdf`. Both private files
  match poppler's rendering of their payload (mean difference 0.005 and 0.025); `cwk` grows
  by 8.7 MB, the wasm module by 4.3 MB.
- Licence: MIT only (ADR 0048, supersedes ADR 0006). `LICENSE-MIT` is now `LICENSE`;
  `LICENSE-APACHE` is removed; every crate, the desktop app and `web/package.json` say `MIT`.
- Embedded objects printed as AppleWorks 6 prints them (ADR 0045): spreadsheet frames in
  drawings and word-processing documents draw the cells they show (widths, heights, styles,
  number formats, borders, grid; a second frame of one sheet continues below the first),
  with the frame's fill before and border after them; chart objects are decoded (charted
  cells, gallery type, title, title/legend/plot boxes: `docs/format/charts.md`) and print
  their frame and title (the plot is not drawn yet); drawing pages are cut to their cell of
  the canvas and objects crossing a page edge print on both pages (`RenderPage::clip`);
  pictures turn by their rotation and mirror when their record says so (PDF, HTML, SVG; the
  SVG writer also turns text frames). Public prints: drawings layout 0.083 → 0.063, words
  0.963 → 0.980; word processing 0.139 → 0.136, 0.973 → 0.976; spreadsheets 0.211 → 0.210.

- Databases print in their current layout (ADR 0044, `docs/format/database.md`): the
  layouts after the cell table (graphics zone, parts with kind, sort field and height), the
  current layout from the database window record, the record list (print order, found set),
  field objects (field, font, format, alignment; v1–3 inline, v5 by style), summary fields
  (`SUM`/`COUNT`/`AVERAGE`/`MIN`/`MAX` and arithmetic) over sub-summary groups. PDF, HTML,
  SVG and PNG print the header and footer per page and the body per record, page breaks by
  part height, introduction layouts on one page, checkboxes and pop-up menus as AppleWorks
  draws them. Public databases against AppleWorks 6's prints: same page count 8 → 44 of 44,
  layout 0.691 → 0.160, words 0.259 → 0.955; other kinds unchanged. CSV, Markdown and text
  keep the table of all records.
- Desktop app (ADR 0043, `docs/desktop.md`): `desktop/` (crate `cwk-desktop`, its own cargo
  workspace, Tauri 2.13.1) wraps the static web viewer unchanged, still parsing with the wasm
  module in the web view. File associations (`.cwk`/`.cws`/`.cwd`; on macOS also the type
  codes `CWWP`/`CWDB`/`CWSS`/`CWGR`/`CWPT` and creator `BOBO`; a MIME type with the `BOBO`
  magic in the .deb), files from the command line and macOS open events, File > Open… and
  Save As… menus, drag and drop, and saves through the native save panel. Minimal
  capabilities: four app commands (read a file the user opened, once; write a path the user
  picked) and event listening; no fs, shell, http or dialog permission for the page; CSP as
  the web viewer's. `make desktop-check`, `make desktop`, `make desktop-deny`,
  `scripts/desktop-docker.sh` (build, tests and a headless start without webkit2gtk).
  `release.yml` builds and attaches macOS universal `.dmg`/`.app`, Linux `.deb`/AppImage and
  Windows `.msi`/NSIS installers (ad-hoc signed; hooks for Developer ID signing).
- Web viewer: the views reach the parser through `web/src/lib/engine.js` (`open`, `tab`,
  `cancel`), so a native backend could replace the wasm worker later; `native.js` is the
  desktop adapter (inactive in browsers). `tools/wasm/bench.cjs` times open + PDF in wasm
  (1.1–1.5x native `cwk pdf` on the largest public files, 1.9x on 100 MB).
- `tools/licenses/third_party.py --desktop`: the licences of the desktop app's crates.

- Text measured as AppleWorks prints it (ADR 0040, `docs/format/text-measure.md`): every
  glyph advances by its width rounded to a whole point (QuickDraw), so lines break where
  AppleWorks broke them more often; the PDF spreads each run to that width. A word-processing
  document has no textless pages past its stored page count (shapes below the last page
  AppleWorks printed). Date fields print `m/d/yy`. AppleWorks's own prints: private same page
  count 797 → 799 of 800, mean layout difference 0.087 → 0.076, words 0.978 → 0.980; public
  word processing layout 0.150 → 0.139.
- Emulator comparison: ours is rendered at the moment AppleWorks printed (`print_time.py`,
  `CWK_NOW` from `%%CreationDate`), since its date fields print that moment; `word_misses.py`
  no longer counts a word found inside an unrelated word as split; new `line_offsets.py`,
  `line_stats.py` (baseline and line-start offsets per line) and `run_widths.py` (the widths
  AppleWorks laid runs out with, from its PostScript); `compare.sh` limits the scoring
  container to `CWK_EMU_JOBS` CPUs (default 6).
- Spreadsheets print the way their saved print settings say (ADR 0042): print range (else
  A1 to the cell table's end within the document size), row and column headings and the cell
  grid only when the document shows them, cell borders, the default row height, saved row page
  breaks, pages across first, text on the row's bottom, right-aligned text running left over
  empty cells, drawn objects on the page that shows their place. New in the parser:
  `Spreadsheet::print` (`SheetPrint`, `CellRange`), `Spreadsheet::row_breaks`,
  `CellFormat::borders` (`BORDER_LEFT` …). PDF, HTML and Markdown print dates as AppleWorks
  spells them (`8/2/01`, `Jul 7, 1997`) and general numbers with thousands separators when the
  format asks; CSV is unchanged. AppleWorks's own prints of the 50 public spreadsheets: same
  page count 35 → 49, mean layout 0.594 → 0.211, words in order 0.256 → 0.820.
- Drawings print like AppleWorks (ADR 0041): every page of the `DocInfo` grid (pages across ×
  down, empty pages too, nothing past it), each page a cell of the canvas, an object on the
  cell holding its centre; header and footer in their master-page frames; frame fills and
  borders drawn behind text boxes; text frames turned by their stored rotation (PDF, HTML;
  frames and pictures now keep the rotation word, `GraphicObject.rotation`); line widths read
  as 8.8 fixed point (hairlines). Public drawings against AppleWorks 6's prints: same page
  count 68 → 95 of 95, mean layout 0.158 → 0.084 (on the pages scored before: 0.092, words
  0.911 → 0.926).
- Reduce or Enlarge (ADR 0039 addendum): `PrintRecord.sheet` (new) and
  `PrintRecord::print_scale()`; the PDF page is the physical sheet with the page scaled onto
  it (`DocumentInfo::print_scale`, `PrintScale`). Public word-processing pages of another size
  than AppleWorks's 357 → 4.
- Paper from the print record (ADR 0039): PDF, HTML and SVG pages take the size of the print
  record's paper (`PageSetup::paper_size()`, new), which AppleWorks prints on, when it differs
  from the `DocHeader` page size; margins, text area and pagination keep the `DocHeader` page.
  `cwk info` adds `printed on: W x H pt (print record)` in that case. AppleWorks's own prints:
  private pages of another size than AppleWorks's 204 → 5, mean layout difference 0.111 →
  0.090; public: three teacurran files with a portrait `DocHeader` and a landscape record now
  print landscape like AppleWorks (layout 1.000 → 0.034 and 0.232 → 0.080; the third is blank).
- Line breaking: a line may break after a hyphen inside a word (`self-` / `contained`), as
  AppleWorks does (2,860 such line ends in 194 private documents). Private words found 0.974 →
  0.978, layout 0.090 → 0.087.
- Emulator comparison (`tools/emulator`): our words are read in drawing order
  (`pdftotext -raw`), like txtwrite gives AppleWorks's, and `words.py` continues a word across
  a touching style change; new `word_misses.py` classifies the missed words by cause. Private
  words found 0.775 → 0.974 with main's render (the misses were reading order and word split,
  not text we drew differently; `docs/learnings/print-comparison.md`).
- A natural flow for library users (ADR 0038). `clarisworks::open(path)`, `open_bytes(bytes)`
  and `open_with(path, &limits)` open a file in one call under the default safety limits, with
  one error type `clarisworks::Error` (`Io`, `Parse`, `Limit`). New `Document` methods:
  `kind()`, `generation()`, `encoding()`, `text()`, `title()`, `author()`, `has_tables()`,
  `has_pictures()`, `tables()` and `main_table()` (new `Table` enum: `to_csv`, `file_name`,
  `zone_id`). `clarisworks-render` adds `prelude`, the `DocumentExt` trait (`to_pdf`,
  `to_html`, `to_markdown`, `to_svg`, `page_count`, `picture_files`, `convert`), the
  `Converter` options builder, `picture_files` / `OutputFile` (pictures, preview, bitmaps
  and EPS as named files, what `cwk images --bitmaps` writes), `has_decoder`, `safe_url`, and
  re-exports the parser as `clarisworks_render::clarisworks`. Builder methods:
  `RenderOptions::now` / `images`, `MarkdownOptions::html_inline` / `guess_headings` /
  `headers` / `front_matter` / `media`, `FrontMatter::new` / `source`, `MediaLinks::new`.
  The existing functions stay as the low-level layer; `docs/library.md` is rewritten around
  the new flow and the README snippet uses it.
- **Breaking**, hidden from the public API (now under the unstable, `#[doc(hidden)]`
  `clarisworks_render::internals`): the modules `build`, `fonts`, `inline_object`, `layout`,
  `links`, `markdown_writer`, `metadata`, `pict` and `run_field` (e.g.
  `clarisworks_render::build::reading_order` → `Converter::warnings`,
  `links::safe_url` → `safe_url`, `pict::DECODED_QUICKTIME_CODECS` → `has_decoder`,
  `metadata::DocumentInfo` / `markdown_writer::{render_markdown, MarkdownOptions, …}` → the
  crate root). Removed: the deprecated `markdown_writer::write_markdown` (use
  `render_markdown_with`). `model` and `style` stay public.
- **Breaking**, `#[non_exhaustive]` so later additions are not: the enums `ParseError`,
  `LimitedParseError`, `LimitKind`, `RenderError`, `HtmlImages`, `MediaMode` (a `match` needs
  a `_` arm), and the structs `Document`, `RenderOptions`, `MarkdownOptions`,
  `MarkdownDocument`, `FrontMatter`, `MediaLinks`, `DocumentInfo` (build them with `Default`
  and the builder methods instead of struct literals; fields stay readable and writable).
- WebAssembly: new `renderSvg(bytes, encoding)` and `ViewerDocument.svg(encoding)` (one SVG
  string per page, as `cwk svg`, under `Limits::default()`). `docs/javascript.md` presents
  `ViewerDocument` as the way to use the module and the one-shot functions as conveniences.
  The viewer's tables and picture files now come from the library (`Document::tables`,
  `picture_files`); output unchanged.

- Emulator: AppleWorks gets a 320 MB memory partition, set offline on the ready image
  (`tools/emulator/set_memory.sh`, `size_resource.py`); its 10 MB default made big documents
  fail with "not enough memory" and take their batch down (322 of 1,122 private documents).
  A sample of 40 of them now prints in full. `compare_pages.py` turns landscape pages that
  LaserWriter printed turned (pixel sizes differ by rounding): pages with a different size
  369 to 204, mean layout difference 0.145 to 0.111 on the private set. The desktop printer
  has its own PPD with A4 as default paper (`CWK_EMU_PAPER`), `CWK_EMU_RAM` sets guest RAM.
- Library API shape (ADR 0037): `clarisworks-render` has one call per format at its root:
  `render_markdown` / `render_markdown_with` (with `MarkdownOptions`, `MarkdownDocument`,
  `MediaMode`, `MediaLinks`, `FrontMatter`) next to `render_pdf` and `render_html`, and the
  new `render_svg(doc, encoding) -> Vec<String>` (one SVG per page; the writer moved from the
  CLI, `cwk svg` output byte-identical). New PNG helpers `picture_png`, `encode_png` and
  `bitmap_png` (8-bit RGBA, what `cwk images` writes; `cwk images` and the web viewer's
  downloads now use them, output byte-identical), `decode_picture`, `RgbaImage` and
  `DocumentInfo` re-exported at the root. `RenderError` gains `UndecodablePicture` and `Png`.
  `markdown_writer::write_markdown` is deprecated (renamed `render_markdown_with`). Narrowed:
  `clarisworks::GraphicStyle::from_bytes` (its parameter type was never exported) and the
  Markdown writer's internal link helpers are crate-private. `clarisworks-wasm` re-exports
  `ViewerDocument` and `ViewerFile` for Rust users; the JavaScript API is unchanged. Recipes
  for PNG pictures and SVG pages in `docs/library.md`.
- WebAssembly: the one-shot exports (`parseToJson`, `plainText`, `renderPdf`, `renderHtml`,
  `renderMarkdown`) now parse under `Limits::default()` like `ViewerDocument`; they had no
  caps on users' files.

- Library and JavaScript documentation (ADR 0036): `docs/library.md`, a guide to the Rust
  crates (which crate, git dependency, bytes to `Document` to text, CSV, pictures, PDF, HTML,
  Markdown; the model; encodings; limits and safety; errors; `RenderOptions::now`;
  `HtmlImages`; ten recipes, every one compiled by `cargo test`), and `docs/javascript.md`
  (building, loading in a browser, worker or Node, every export and `ViewerDocument` method,
  memory and limits; a test fails when an export is missing). `clarisworks`,
  `clarisworks-render` and `clarisworks-wasm` now document every public item
  (`missing_docs`); crate docs have examples that run against a tiny synthetic fixture
  (`crates/clarisworks/tests/fixtures/hello.cwk`). `make check` runs the new `make doc`
  (rustdoc, warnings as errors). No API changes: a few large modules were split, with every
  public path re-exported.
- Ground truth from AppleWorks itself (ADR 0031, `tools/emulator/`): AppleWorks 6 runs in
  Mac OS 9.2.2 under QEMU (Docker, no network), installed unattended by `setup.sh` (downloads
  with SHA-256, replayed GUI steps); `print_docs.sh` prints every page of every document in a
  folder to PostScript (manifest JSONL, 150 dpi page PNGs, word boxes), `compare.sh` scores
  each page against `cwk pdf`, `record.sh` makes a short demo video. No Apple software or
  output in the repo. Spikes 001 to 004, `docs/learnings/emulator.md`.
- The renderer crate `clarisworks-pdf` is now `clarisworks-render` (ADR 0035): it holds the
  layout and the PDF, HTML, SVG and Markdown writers.
- Release CI (ADR 0020 addendum): a `v*` tag builds and tests the macOS universal and static
  Linux x86_64 binaries and publishes a GitHub Release with both archives and `SHA256SUMS`;
  the tag must match `Cargo.toml`. The smoke tests use the new `--version`/`Usage:` help.
- Licence settled (ADR 0006 addendum): `MIT OR Apache-2.0`, copyright Patrick Debois and
  contributors; new `NOTICE` (AI authorship, clean room, bundled fonts, what is not included,
  trademarks). Release archives and `web/dist` now ship `NOTICE` and `THIRD-PARTY-LICENSES.md`
  (licence texts of the 94 crates compiled in, `tools/licenses/third_party.py`, `make licenses`).
- Conventional CLI help (ADR 0033, `docs/cli.md`): `cwk --help` / `-h` / `help` shows the
  commands grouped (Inspect, Convert, Extract, Browse) with one-line summaries, global options
  and examples; `cwk help <command>` and `cwk <command> --help` show the command's purpose,
  usage, every option with its default, output file names and examples; `cwk --version` /
  `-V` prints the version and licence. Errors are one line plus the command's usage and a
  pointer to its help. Exit codes: 2 for a usage error, now **1** (was 2) for a failed
  conversion. Parsing is unchanged (same flags, defaults, aliases). `docs/cli.md` is
  generated from the help text (`make cli-docs`) and a test fails when it drifts; the README's
  command notes became a commands table.
- Static web viewer (`web/`, ADR 0032, `docs/web-viewer.md`): one page plus a module worker
  and the wasm module, no server: drop files or folders, see the document (sandboxed frame),
  info, text (encoding selector), tables (CSV downloads), pictures (PNG/JPEG/EPS downloads at
  full resolution), PDF, JSON and Markdown (safe preview), with `cwk serve`'s keys. Nothing is
  uploaded; strict CSP, no network after load. `make web` builds `web/dist/` (7.2 MB module,
  3.6 MB gzipped, with the new `wasm-web` cargo profile and `wasm-opt -Oz`); `make check` runs
  `node --check` and `node --test` on the page's scripts. `clarisworks-wasm` exports
  `ViewerDocument` (parse once under `Limits::default()`, then `summaryJson`, `json`, `text`,
  `html(encoding, screen)`, `markdown`, `markdownPreview`, `pdf`, `pdfWarnings`, `tables`,
  `pictures`, `setClock`, `maxFileBytes`) and `ViewerFile`. A tag-triggered workflow
  (`.github/workflows/web.yml`) builds `web/dist` as an artifact; GitHub Pages is not enabled.
- Page breaks as AppleWorks saved them (ADR 0029): `TextFrame.stored_columns` (`StoredColumn`:
  first character, box, line count and used height of each page column, from the child
  records at the end of a text zone, `docs/format/text-frames.md`). The PDF/HTML layout cuts
  the body at those starts; a body in AppleWorks 6 frames puts each piece into the frame
  AppleWorks saved it in (empty saved columns stay empty, taller lines stay in their frame);
  the single flow moves to the next column there; an object whose bottom edge lies on a page
  break stays on the page above. Private set: page count equal to the stored count
  1,202 → 1,355 of 1,360 (151 more / 7 fewer → 5 / 0), visual 1,210 → 1,222 of 1,364; public
  149 → 153 of 154. Differential unchanged.
- Rendering gaps closed (ADR 0030): two-colour fill and line patterns are tiled 8×8 patterns
  in the PDF (krilla tiling pattern) and HTML (SVG `<pattern>`) instead of their mean colour
  (`clarisworks::pattern_rows`, `ShapeItem.fill_pattern` / `stroke_pattern`); stored shape
  rotations turn the shape about its centre (`ShapeItem.rotation`; the CLI's SVG turned the
  wrong way); wallpapers fill with libmwaw's colour for them (`wallpaper_colour`); QuickTime
  `'PDF '` pictures are embedded as their own vector page in the PDF (krilla `pdf` feature,
  `RgbaImage.pdf`), a grey stand-in in HTML; spreadsheet cells follow their wrap flag
  (wrapping cells break into lines, others stay on one line) and are clipped to their cell
  (`TableItem.clips`); condensed / extended runs are 1 point tighter / looser and measured
  (`TextStyle.letter_spacing`), double underlines (face 0x2000 and the AW6 second face word,
  `CharRun.line_face`) draw two bars, outline and shadow draw hollow letters. Private set:
  visual 1,210 → 1,220 of 1,364, stored page count matched 1,202 → 1,213 of 1,360; public
  visual 41 / 41, differential unchanged.
- PDF/HTML pagination (ADR 0027): page number, page count, section number and page-in-section
  fields in flowing body text and frame chains show the page they land on (laid out as
  placeholders, filled after pagination: `clarisworks_render::run_field`); footnotes sit at the
  bottom of their mark's page under a rule, the body stops above them and long notes continue
  on the next page (`layout::PageNotes`); superscript / subscript runs (face bits 0x100–0x800)
  are raised or lowered and shrunk as libmwaw maps them (`TextStyle.rise`), with room in the
  line; tab leaders are drawn. Plain text and Markdown unchanged. Private set: visual
  1,208 → 1,210 of 1,364, stored page count matched 1,173 → 1,202 of 1,360; public 146 → 149
  of 154.
- Links and bookmarks (ADR 0028, `docs/format/marks.md`): `Document.marks` (`Mark`, `MarkKind`
  bookmark / URL / document link, `MarkAnchor`; `Document::bookmark`, `Document::text_marks`;
  `Limits::max_marks`) from the v5 `MARK` zone (49 public files: 53 bookmarks, 24 URL links,
  361 document links; libmwaw emits none). PDF: link annotations, a named destination per
  bookmark, the bookmarks as the outline (else the body's headings, `DocumentInfo::for_pdf`).
  HTML: `<a href rel="noopener noreferrer">` and `id` anchors. Markdown: `[text](url)`;
  anchors and links to them with `--html-inline`. Only `http`, `https` and `mailto` URLs
  become links (`clarisworks_render::links::safe_url`). Plain text is unchanged.
- Markdown: page-anchored pictures of a word-processing body go between the paragraphs
  around them on their page instead of after the text.
- `cwk serve`: the markdown tab shows the Markdown rendered with its pictures (pulldown-cmark,
  raw HTML shown as text, unsafe links dropped) and offers `/mdzip`, a `.zip` of the
  Markdown and its full-resolution pictures (our own stored-only ZIP writer).

- Spreadsheet cell fonts: `Cell.font` (font, face, size, colour from the style's `CHAR`
  record); the PDF/HTML table draws cells in it; general numbers show in full there
  (`1214950`, not `1.21495e+06`).
- List labels: `Ruler.list` (`ListLabel`, `ListStyle`: bullet, diamond, checkbox, leader,
  Harvard, legal, A./a./1./I./i.; outline level) from v4–6 rulers; PDF and HTML paragraphs start
  with their label, numbered per level. Plain text unchanged (libmwaw prints no labels).
- Spreadsheet column widths and row heights: `Spreadsheet.column_widths`, `row_heights`,
  `column_width()`, `row_height()`; the PDF/HTML table uses them and hides rows of height 0.
  Equal to libmwaw's widths in 50 of 50 and heights in 49 of 50 corpus spreadsheets.
- Date and time fields (0x04, 0x05): PDF and HTML show the moment of conversion
  (`RenderOptions { now }`, `ConversionTime`, `build_pages_with_options`, `render_pdf_with`,
  `render_html_with`); `cwk pdf`, `cwk html` and `cwk serve` pass the local time, or `CWK_NOW`
  for reproducible output; plain text stays empty, as libmwaw (ADR 0024; `jiff` in the CLI).
- Spreadsheet cell formats: `Cell.format` (`CellFormat`: `NumberFormat` general / currency /
  percent / scientific / fixed / 5 dates / 4 times, digits, thousands, parentheses,
  `CellAlignment`, wrap, lock) from the `CELL` style list (v4–6) or the cell header (v1–3),
  `Cell.style`, `StyleDef.cell_format_id`, `Cell::shown_text`. `cwk table` and the PDF/HTML
  table show `$1,234.00`, `42.53%`, `01/19/98` instead of `1234`, `0.425296`, `34352`, aligned
  as the cell says; `cwk text` follows libmwaw's spelling: text matches 287 → 298 of 346.
- Document summary: `Document.summary` (`DocumentSummary`: title, category, description,
  author, version, keywords from the v4–6 header). `cwk info` prints it; PDFs carry it as their
  document information and HTML pages in `<title>` and meta tags (`write_pdf_with_info`,
  `write_html_with_info`, `clarisworks_render::metadata::DocumentInfo`). 281 public and 132
  private files have one, the same files libmwaw gives metadata.
- Markdown export (ADR 0026, `docs/specs/markdown.md`): `cwk md [--out FILE|DIR] [--images
  DIR|--no-images] [--embed] [--html-inline] [--no-heading-guess] [--headers]
  [--front-matter]`, `clarisworks_render::markdown_writer::{write_markdown, render_markdown}`,
  WASM `renderMarkdown(bytes, encoding)`, and a markdown tab (key `8`) with a `/md` download
  (`text/markdown; charset=utf-8`) in `cwk serve`. CommonMark + GFM in the zone reading order:
  emphasis placed to satisfy the flanking rules, escaping, headings from named styles and a
  switchable guess, typed bullet/number lists, `[^n]` footnotes, pipe tables, pictures as
  full-resolution files, `data:` URIs or placeholders. The core crate now exports
  `text_reading_order`, `body_reading_order`, `TextPiece` and `decode_runs`. Checked with
  `pulldown-cmark` (dev-dependency) on the 349 public files; 1367/1367 private documents
  convert, no panic.
- HTML pictures: full resolution again by default (`cwk html`, WASM `renderHtml`, the viewer's
  new "download HTML" link); only the viewer's on-screen document tab shrinks them
  (`RenderOptions { images: HtmlImages::FitToFrame, .. }` for `render_html_with`, next to
  `now`). PDF and `cwk images` never shrink. `write_html_with_info` takes the same
  `HtmlImages`.
- Spreadsheet tables: one cell style lookup (`Cell.style`, `None` in v1–3) gives each cell
  its format, font and fill; column widths are kept in points (`Spreadsheet.column_widths:
  Vec<u16>`, was units of 2 points on one branch); stored row heights replace the fixed
  14-point rows, hidden rows and their fills are left out.
- Markdown: ruler list labels make list items (`-` for bullets, `1.` for numbered styles) and
  the front matter takes the summary's title and author; spreadsheet tables show formatted
  numbers (`$45,000.00`).

- Limits: the default file cap is 512 MiB (was 64 MiB); `cwk serve` refused real AppleWorks 6
  documents with photos (up to ~100 MB).
- Graphics: gradient fills (`Document::gradient`, `Document::gradients`, `Gradient`,
  `GradientShape`: the 32 built-in gradients and the document's own list in the `STYL` zone)
  drawn as PDF axial/radial shadings and SVG gradients; arrow heads on lines; text boxes
  inside inline graphics. Spreadsheets: cell style ids (`Cell::style`), `GRPH` graphic styles
  (`StyleSheet::graphics`, `GraphStyle`, `StyleDef::graphic_id`), `Document::cell_fill`,
  stored column widths (`Spreadsheet::column_widths`) — cell fills under the grid, columns at
  their stored width, 14 pt rows. Private visual score 1128 → 1132 of 1364.
- HTML (viewer screen only, see above): pictures shrunk to at most 2 pixels per frame point before encoding, opaque PNGs as
  RGB, oversized JPEGs replaced by a smaller PNG; pictures decoded once per layout. A 72 MB
  photo document's HTML went from 61.7 MB / 10.6 s to 3.1 MB / 1.3 s.
- PDF/HTML layout (ADR 0023): lines advance by QuickDraw's whole-point font metrics — the
  classic Mac families by their measured Mac OS 9 `GetFontInfo` values, other fonts by the
  Liberation face's ascent, descent and line gap each rounded — so pages break where
  AppleWorks broke them (private set: stored page count matched 1,010 → 1,173 of 1,360;
  visual score 1,128 → 1,199 of 1,364). Single-flow bodies fill their section columns
  (`TextSection` column widths, gaps and new-page start; `column_layout`), column breaks
  move to the next column, and text wraps around page objects with text wrap set.

- `cwk serve` navigation: a folder sidebar on the file page (current file highlighted), path
  breadcrumbs, a sticky bar with tabs, previous/next (keeping the tab and search) and the
  positions "n / N in folder" and in the whole list; tabs with nothing to show (no tables, no
  pictures) are disabled; "back to the index" opens the file's folder and marks the file.
  Keyboard shortcuts (`←`/`→`/`j`/`k`, `1`–`7`, `u`/`Esc`/`Backspace`, `/`, `↑`/`↓` + `Enter`
  on the index, `?` help) and filter-as-you-type come from one static script,
  `/assets/app.js`, embedded in the binary; only the index and file pages may load it
  (`script-src 'self'`), `/html` stays script-free and sandboxed (ADR 0022).

- `cwk serve` replaced the Python web viewer in deployment; `tools/viewer/` is removed
  (ADR 0019).
- QuickTime pictures: `Picture::quicktime` (`QuickTimeImage`: codec, size, depth, payload
  range) for PICTs whose image is a `$8200` opcode and for the `QTIM` records of QuickTime
  picture objects (`PictureFormat::QuickTimeRecord`, linked from
  `ObjectKind::QuickTime { data_offset }`); `Limits::max_quicktime_pixels`. JPEG images decode
  with `zune-jpeg` (ADR 0021): embedded as JPEG in the PDF and HTML, written as `.jpg` by
  `cwk images`; codecs without a decoder are kept and warned about, never drawn black.
  Private set: 46 JPEG photos in 14 documents were missing (12 blank first pages), now shown.

- macOS builds from Linux: `make macos` cross-compiles a universal (arm64 + x86_64, macOS 11+)
  `cwk` with cargo-zigbuild and Zig, no Apple SDK, into `target/dist/` with a tarball holding
  the README and licences; `make dist-linux` builds a static musl binary; a tag-triggered
  release workflow builds and tests natively on macOS (ADR 0020, `docs/building.md`).
- Header: generation byte (ClarisWorks 1 to AppleWorks 6) and document kind.
- Text frames found by scanning `DSET` tags and validated against the chunk descriptors.
- Character runs (font id, face bits, size) for all generations.
- Plain text rendering matching libmwaw's paragraph and page-break handling.
- `cwk info|text|json` CLI and a WebAssembly build (`parseToJson`, `plainText`).
- Corpus fetcher, libmwaw oracle, differential report and libmwaw coverage report.
- Pictures: embedded PICT and the saved preview (`Document.pictures`); `cwk images` writes
  PNG (via `oxideav-pict`) or the original `.pct`; `cwk info` lists pictures; the differential
  compares pictures with libmwaw's (`reports/images.md`).
- Graphics zones (`Document.graphics`): every object's bounds, kind (rectangle, rounded
  rectangle, oval, line, arc, polygon/Bézier, text frame, group, picture, other zone frames),
  z-order, rotation and style (line width/colour, fill colour/pattern/gradient/wallpaper);
  colours are the shared `Rgb` from the default palette. Graphic object counts are capped by
  `Limits::max_graphic_objects` in `parse_with`.
- Zone graph and libmwaw's reading order (ADR 0014): `plain_text` of word-processing files and
  drawings sends headers, footers, page-placed text boxes, inline groups, footnotes and merge
  fields in libmwaw's order; spreadsheet and database documents keep their grid. Differential
  202 → 287 of 346 files (all 154 word-processing files, 95 of 99 drawings).
- `Document::layout()`: pages with placed objects in page coordinates; the page size comes from
  `Document.page` (US Letter when unknown).
- `cwk svg`: one SVG per page.
- Text sections (`TextFrame.sections`: columns, header/footer zones).
- Placement: pictures with an extended PICT v2 header are decoded at their source rectangle
  (they were cropped and enlarged); inline graphics sit in their text line at the token's
  position, sized by their zone's object bounds (`clarisworks_render::inline_object`); a body in
  linked frames flow line by line, column and section breaks start the next frame. Private
  visual score 894 -> 1128 of 1364 (`docs/learnings/visual-checks.md`); public 39 -> 41 of 41.
- PDF: frames, shapes and pictures placed by `Document::layout()` (hooks 7–9), drawn behind
  the body; bodies and text boxes kept in linked frame chains (AppleWorks 6 columns) flow
  through their frames; narrow fonts (Arial Narrow) drawn 82 % wide. Visual comparison on the
  private AW6 set (`tools/visual`): 363 -> 894 of 1364 first pages match their saved preview.
- Resource limits for untrusted input: `Limits`, `parse_with`, `probe` (ADR 0017).
- Kaitai Struct spec `docs/format/clarisworks.ksy` (header, `ETBL`, `SNAP`, text `DSET`),
  checked against the corpus by `make ksy-check`; `deny.toml` + `make deny`; `make msrv`
  (`rust-version` corrected to 1.95).
- Painting bitmaps (`Document.bitmaps`, `Bitmap::to_rgba`): 1/2/4/8-bit indexed, 16-bit
  RGB 5-5-5 and 32-bit; `cwk images` writes `<name>-bitmap-<n>.png`.
- Embedded EPS (`Document.postscript`, `PostScript::bounding_box`); `cwk images` writes
  `<name>-eps-<n>.eps`; the image differential counts EPS (missed pictures 1 -> 0).
- Fuzzing: cargo-fuzz target `parse` (`make fuzz`, nightly) and a stable mutation test in
  `make check`; fixed an out-of-memory on a huge text character count.
- Text tokens (`TextFrame.tokens`): footnotes, inline graphics, page-number/page-count fields
  and mail-merge fields with their names. `plain_text` prints footnote markers and text, `«field»` names
  and the text boxes of inline graphics as libmwaw does (ADR 0009). All word-processing files
  now match or are contained in libmwaw's text; 165 matches overall (was 159).
- Text frames whose character runs do not validate are kept without runs (23 zones in 14
  corpus files were lost).
- Encoding detection (`Document::detect_encoding`, `EncodingChoice`): Shift-JIS,
  Windows-1252 or Mac Roman from the text bytes; `cwk text --encoding auto` is the default and
  the WASM `plainText` accepts `auto` (ADR 0010). `reports/encodings.md`.
- Spreadsheets and databases (`Document.spreadsheets`, `Document.databases`): cell table
  walk, integer / 80-bit / text / formula cells with saved results, formulas decoded to
  `=A1+B2` text, database field directory (names, kinds, formulas, choices) and records.
  `cwk table` prints CSV or writes one file per table (`--out`); table documents' plain text is
  their tab-separated grid. Differential compares with `mwaw2csv` (`reports/tables.md`): 90 of
  92 tables match; text matches rise from 159 to 196 files.
- HTML rendering (ADR 0018): `clarisworks_render::write_html` / `render_html`, a second writer
  of the PDF layout model (absolutely placed text spans, PNG `data:` URIs, inline SVG shapes
  and table grids, escaped text, strict CSP, no script); `cwk html [--out FILE] [--encoding
  ...]`, WASM `renderHtml(bytes, encoding)` (feature `pdf`).
- PDF rendering in pure Rust (`clarisworks-render`, ADR 0016): reading-order layer, line
  breaking, pagination, headers/footers, embedded pictures, bundled Liberation fonts (OFL 1.1)
  subset into the PDF; `cwk pdf [--out FILE] [--encoding ...]`, WASM `renderPdf(bytes,
  encoding)` (cargo feature `pdf`), `make pdf-smoke`. Page setup, font names, rulers, frames,
  tables and bitmaps plug in through `build/hooks.rs`.
- PDF: hooks wired to the parsed model. Page size and margins from the page setup (sanity
  checks, margins kept inside the printer's imageable area), header/footer frames by the
  `DocInfo` zone ids and laid out per page with page numbers; font families from the font
  table; run colours; paragraph rulers (alignment, indents, spacing, fixed line heights, tabs)
  with justified lines and right/centre/decimal tabs in the line layout; footnote marks `[n]`,
  numbered end notes and `«merge fields»`; column and section breaks end paragraphs;
  spreadsheet and database documents as paginated table grids (down, then across); painting
  documents' bitmaps as images. Corpus: 349/349 render, 1 809 pages.
- Styles and page setup (ADR 0013): `Document.page` (size, margins, header/footer zones, page
  counts, print record), `Document.fonts` with `font_name` and `font_encoding_hint` for every
  generation, `CharRun.color`, `TextFrame.paragraphs` with resolved `ruler_id`,
  `Document.rulers` (alignment, indents, line spacing, space before/after, tabs) and named
  styles (`Document.styles`). `cwk info` prints page, fonts, ruler and style counts.
  `make page-oracle` + `reports/pages.md` compare page setups with libmwaw.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
- Web viewer (`tools/viewer/cwk_viewer.py`, standard-library Python, `docs/viewer.md`): browse a
  folder of documents with search and a folder tree; per document `cwk` info, text (encoding
  selector), tables as HTML, pictures as a grid, PDF inline and JSON, with exit code and stderr
  of every run. Runs `cwk` on demand (timeout, worker limit) and caches per document version and
  `cwk` build; GET only, root-confined paths, escaped HTML and a strict CSP.
- `cwk serve` (ADR 0019, `docs/viewer.md`): the web viewer inside the CLI, pure Rust, no new
  dependency. Tabs document (first; the `cwk html` rendering in a sandboxed frame),
  info, text, tables, pictures, pdf, json; conversions in process under `Limits::default()`,
  cached in memory (LRU by bytes, keyed by path, mtime, size); files without an extension are
  listed when their header says ClarisWorks. Same security rules as the Python viewer on a
  small hand-written HTTP/1.1 server: GET/HEAD only, 8 KiB heads, bounded workers, root
  confinement, CSP and nosniff, panics caught per request. `cwk images`/`table` now render in
  memory before writing (same files). The Python viewer is retired once `cwk serve` is deployed.
- Encoding detection asks for positive evidence: Shift-JIS needs a Japanese font, Windows-1252
  needs a Windows-only lowercase accent or apostrophe and no undefined byte (ADR 0010
  amendment). `tools/survey/encoding_check.py` checks detection against an oracle set.
- Plain text decodes `Symbol`-font runs with the Symbol character set (`symbol_char`,
  `decode_symbol`).
- Pictures holding a QuickTime `'tiff'` image (AppleWorks 6 photos) decode in `cwk images` and
  the PDF renderer instead of turning black (`clarisworks_render::pict::decode_pict`).
- `Document::inline_pictures(zone_id)`: the pictures an inline graphic token shows; the PDF
  reading order draws them at their paragraph, not after the body.
- Plain text: after a title page, header and footer text comes at the body's first page break,
  as in libmwaw's text output (private set: 1366 of 1367 files now match libmwaw's text).
