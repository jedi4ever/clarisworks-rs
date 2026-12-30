# 0060. Page grid, info pane and page in the URL

Status: accepted (2026-12-30). Extends [ADR 0032](0032-static-client-side-web-viewer.md) and
[ADR 0050](0050-github-pages-viewer-and-embedding.md).

## Context

The static viewer showed a document as one long frame of pages (the document tab) or the
browser's PDF viewer. There was no overview of a long document, no way to see what a file
holds at a glance beside it (the info tab replaces the document), and no way to link to a
page: `?page=` only set the PDF tab's first page and the URL never changed while reading.
The sibling viewer for Keynote decks (keynote-rs) has a slide grid (`G`), an info pane with
the deck's facts and media (`I`) and `?slide=N`; the maintainer wants the same here, for every
kind (word processing, drawing, spreadsheet, database, painting, presentation).

The document tab's frame is `<iframe sandbox="">` from a `blob:` URL: no script, an opaque
origin. The page cannot read its scroll position or its DOM, and that isolation is a promise
(ADR 0032) we keep.

## Decision

1. **Thumbnails are the layout's own pages, as SVG, drawn on demand.** `ViewerDocument` gains
   `pageCount(encoding)`, `pageSvg(encoding, page)` and `documentInfo(encoding)`
   (`viewer/pages.rs`, `viewer/facts.rs`, `viewer_page_bindings.rs`). The document is laid
   out once per encoding and the layout kept; the document tab's screen HTML is written from
   that same layout (`write_html_with_info`, byte for byte what the converter wrote before),
   so the grid costs no second layout. `pageSvg` writes one page with
   `clarisworks_render::write_svg_page(page, print_scale, HtmlImages::FitToFrame)`: the `cwk
   svg` page with pictures shrunk to their frames, the same pages the PDF and HTML draw (ADR
   0049). The page shows each SVG in an `<img>` from a `blob:` URL (no script, no loads;
   `img-src blob:` was already allowed), asks only for pages whose cell is within 300 px of
   the screen (IntersectionObserver), one request at a time, and drops cells that scrolled
   away before their turn. A 100-page document costs the pages looked at, not 100 renders.
   Rejected: rasterising in the worker (PNG encoding per page, blurry when zoomed, more
   code); the HTML pages scaled down in frames (one sandboxed document per thumbnail).
2. **Fragment links into the sandboxed frame.** The HTML writer gives every page
   `id="page-N"`; the document view points its frame at `blob:…#page-N`. Changing only the
   fragment scrolls the frame without reloading it, and needs no script inside it. The PDF
   view reopens its `<object>` at `#page=N` (the browser's PDF viewer reads the fragment only
   when it loads).
3. **One current page, in the address as `?page=N`**, the parameter `params.js` already
   read, so old links keep working and `src`, `view` and `embed` stay beside it. Page 1 drops
   it. Every change uses `history.replaceState`, grid jumps included: paging is reading, not
   navigation, and a reader paging through 60 pages should not need 60 *Back*s to leave.
   Rejected: `#page=N` (the hash is the help overlay's and would clash with `:target`
   handling, see the help fix); `pushState` for grid jumps (needs `popstate` handling and makes
   *Back* behave differently depending on how a page was reached). A page past the end is
   clamped to the last one with a notice (`page-url.js`, tested). Since the frame's scroll is
   invisible to the page, the page number follows the pager, the grid, the pane and the keys
   `n`/`p`, not the reader's scrolling inside the frame; that is the price of the frame's
   isolation and is documented.
4. **The grid is a mode over the tab** (key `g`, button), not a ninth tab: it covers the
   content, which stays as it was, and `Esc`/`g` returns to it. Click or `Enter` opens the
   page in the document view (in the PDF when that is the tab); arrows, `Home`, `End`,
   `PageUp`, `PageDown` move the focus (`gridStep`, tested). Presentations are labelled
   slides. At most 2000 cells are listed.
5. **The info pane** (key `i`, button) is a side pane, closed by default (in embed mode too),
   with the facts as text rows (`facts.js`, tested: kind, product, pages or slides, page size
   with the paper's name, margins, encoding, words, characters, fonts, pictures, tables,
   charts, movies, summary fields, file size and date; the format stores no creation or
   change date), a Media section built from the pictures tab's own files (no second decoder;
   PNG/JPEG shown, others as a label, each opening full size in a new tab and downloadable)
   and a Pages section sharing the grid's thumbnails. Under 900 px wide it lies over the page.
   The pane shows only what the tabs already show, so in embed mode the embedding page learns
   nothing new.
6. **Embedding**: the `page` URL parameter and the element's `page` attribute open at a page;
   a new `clarisworks:goto {page}` message (parent → viewer, exact keys, 1 to 100000) and the
   element's `goto(page)` move an open viewer without reloading it (a reload would lose a
   posted file). Nothing new goes out to the host.
7. **Where it runs**: the static viewer and the desktop app (which loads the same
   `web/dist`, ADR 0043). `cwk serve` has its own Rust-rendered pages (ADR 0019) and gets only
   the page anchors (`/html` pages now carry `id="page-N"`, so `…#page-7` works there);
   porting the grid and pane to it means a page route per thumbnail (`/svg?p=…&page=N`) and
   the same JavaScript against those routes, left for when someone asks.

## Consequences

- The worker keeps one layout per open document (the last encoding asked), on top of the
  parsed document: a photo-heavy file holds its decoded pictures until another file or
  encoding replaces it. The HTML tab needed that layout anyway; the PDF tab still lays out on
  its own.
- Tests: `viewer_pages_test.rs` (page count, per-page SVG equals `cwk svg` without pictures,
  the shared-layout HTML, facts, one page per slide), `browser_test.rs` (the exports in
  Chrome), `web/test/pages.test.js`, and browser tests `pages_test.rs`, `grid_keys_test.rs`,
  `info_pane_test.rs`, `narrow_test.rs` (the frame really scrolls to `#page-N`; `CWK_E2E_SHOTS` saves screenshots).
