# 0065. `cwk serve` gets the page grid and info pane

Status: accepted (2026-12-31). Extends [ADR 0060](0060-page-grid-info-pane-and-page-in-the-url.md),
[ADR 0019](0019-cwk-serve-web-viewer.md) and [ADR 0022](0022-cwk-serve-keyboard-script.md).

## Context

ADR 0060 gave the static web viewer a page grid (`g`), an info pane (`i`), a pager (`n`/`p`)
and `?page=N`, and left `cwk serve` with only the HTML pages' `#page-N` anchors: "porting the
grid and pane would need a per-page SVG route and the same JavaScript". The maintainer's
viewer on the home server is `cwk serve`, so that is where the features are missed most.
Two copies of the grid, the pane and the facts would drift apart (one already had a bug, see
below), so the port should share code rather than repeat it.

## Decision

1. **The same JavaScript.** The file page loads one module, `/assets/pages.js`
   (`crates/cwk-cli/src/serve/pages.js`, about 130 lines), which imports the web viewer's own
   modules: `page-nav.js` (current page, pager, `?page=N` with `replaceState`, clamping with
   a notice), `grid.js`, `thumbs.js` (lazy thumbnails, one at a time), `info-pane.js`,
   `facts.js`, `page-url.js`, `dom.js`, `files.js`. They are compiled into the binary with
   `include_str!` from `web/src/lib` and served at `/assets/lib/<name>.js`, exact paths only
   (a test fails when a served module imports one that is not served). `pages.js` only adapts:
   it answers `PageNavigator`'s questions from server routes instead of the worker, points the
   document frame at `#page-N` and the PDF object at `#page=N`, keeps `?page=` on the
   document and PDF tab links, opens the document tab when a grid cell is picked on another
   tab (a page load, since serve's tabs are pages), and handles `g`, `i`, `n`, `p` and `Esc`
   in the capture phase, before `app.js`, whose `Esc` would leave for the index. The style
   rules move from `web/src/style.css` into `web/src/pages.css`, which the web viewer links
   after `style.css` (its dark-mode overrides got a `body` prefix to keep winning) and serve
   inlines into its style sheet. One change to the shared modules: a Media file may carry a
   `url` (serve's `/asset` route) instead of bytes for a `blob:` URL.
2. **The same Rust.** The facts the wasm exports `summaryJson()` and `documentInfo()` return
   move from `clarisworks-wasm` into `clarisworks_render::viewer_summary_json(doc)` and
   `viewer_info_json(doc, encoding, pages)` (the render crate, since the page count is the
   layout's; it gains `serde_json`, already in the tree). The wasm exports call them; so does
   serve. Page thumbnails are `write_svg_page(page, print_scale, HtmlImages::FitToFrame)`,
   exactly what `pageSvg` writes. Unit tests compare serve's output with the wasm crate's
   `OpenedDocument` (a dev-dependency of `cwk-cli`) byte for byte.
3. **Three read-only routes**, each behind the catalogue's path check (relative path under
   `--root`, symlinks resolved, else 404): `/page.svg?p=&n=&enc=` (`image/svg+xml`; 400 for
   a missing or non-numeric `n` or 0, 404 past the end), `/info.json?p=&enc=` (`{summary,
   info, file: {size, lastModified}}`) and `/media.json?p=` (the pictures tab's files with
   their existing `/asset` URLs). No `scale` parameter: the SVG is vector and the `<img>`
   sizes it; the only scale applied is Page Setup's, as in every writer.
4. **One layout per file version.** `/page.svg` and `/info.json` share a parsed and laid-out
   document per (path, mtime, size, encoding) in a 4-entry LRU (`layouts.rs`, reusing the
   conversion cache's `ByteLru` with a count of 1 per entry); a `OnceLock` per entry makes
   concurrent first requests wait for one layout instead of starting several. A changed file
   is a new key. Thumbnails are written per request, only for cells the browser shows.
5. **Security model unchanged in kind.** No write routes, no new file access, no external
   loads. The viewer pages' CSP gains `connect-src 'self'` (the module's fetches) and
   `img-src blob:` (thumbnails are fetched SVG text shown through `<img>` from `blob:` URLs,
   which runs no script, as in the web viewer); `/html` keeps `sandbox` and no script.
   Without JavaScript the buttons stay disabled and `?page=N` still opens the frame at that
   page (the server writes the fragment).
6. **The `?` help** lists `g`, `i`, `n`/`p` and `Esc` closing the grid, then the pane.

Building the screenshots showed a bug both viewers had: the info pane passed a `null`
(the "first N listed" note, left out) to `replaceChildren`, which printed the text "null"
above the page thumbnails. Fixed in the shared module, with a regression check in both
browser tests.

Rejected: a server-rendered grid and pane (a second implementation in Rust templates, the
drift this avoids); rasterised PNG thumbnails (encoding cost per page, blurry when zoomed);
`<img src="/page.svg">` straight from the server (simple, but it skips the one-at-a-time
queue and would fork `thumbs.js`); a second layout cache inside the conversion steps (their
outputs are byte blobs; a layout holds decoded pictures and is reused across requests).

## Consequences

- `cwk serve` (and the deployed viewer on the home server) has the static viewer's grid,
  pane, pager and page links. Changing those modules changes both viewers; `serve` unit
  tests and the browser tests (`serve_grid_test.rs`, `serve_info_test.rs`) cover the
  server side.
- The `cwk-cli` binary now embeds eight files from `web/src/lib` and `web/src/pages.css`;
  building it needs the `web/src` folder (the Docker build and release builds copy the whole
  workspace already).
- Memory: up to four laid-out documents with their decoded pictures, on top of the byte-capped
  conversion cache (`--cache-mb`). The count is fixed for now; a photo-heavy folder may want a
  byte cap later.
- The document frame's own scrolling still does not move the page number (the frame stays
  sandboxed and script-free, as in ADR 0060).
