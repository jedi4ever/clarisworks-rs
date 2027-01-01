# Web viewer: `cwk serve`

`cwk serve` serves a folder of ClarisWorks documents to a browser and shows, per document,
what `cwk` makes of it: the document itself, `info`, text, tables, pictures, the PDF and the
JSON model. Everything is converted inside the `cwk` process (no external programs, no
Python). It is a reading and debugging aid: every tab shows what went wrong (parse errors,
PDF warnings, a caught panic) above its content. Decisions: ADR 0019. For the same tabs
without a server (the parser as WebAssembly in the browser), see [web-viewer.md](web-viewer.md).

## Running it

```sh
cargo build --release -p cwk-cli
target/release/cwk serve --root ~/documents --host 127.0.0.1 --port 8640
```

| Option | Default | Meaning |
|---|---|---|
| `--root DIR` | `.` | folder served; nothing outside it is reachable |
| `--host ADDR` | `127.0.0.1` | address to bind; `0.0.0.0` / `::` need `--allow-any-host` |
| `--port N` | `8640` | port (`0` picks a free one; the address is printed on stderr) |
| `--allow-any-host` | off | allow binding every interface |
| `--encoding NAME` | `auto` | default text encoding: `auto`, `mac-roman`, `windows-1252`, `shift-jis` |
| `--workers N` | `4` | requests handled at once (1 to 64) |
| `--cache-mb N` | `256` | memory for converted outputs (least recently used go first) |

Bind it to a private address (loopback or a VPN interface), not to every interface: there is
no login. In the container image ([install.md](install.md#7-docker-after-the-first-release))
it listens on `0.0.0.0` inside the container, so publish the port on loopback only
(`-p 127.0.0.1:8640:8640`) and mount the documents read-only. The log (stderr) has one line per request with method, route, status and time;
queries, and so file names, are never logged.

## Pages

| URL | What |
|---|---|
| `/` | search box (`?q=`, every word must occur in the path) and folder tree with file counts and each document's generation and kind; `at=PATH` opens the folders down to a file or folder and marks it (`#current`), `tab=NAME` makes the file links open that tab |
| `/file?p=PATH&tab=document` | the document in a sandboxed `<iframe>` of `/html?p=PATH` (the default tab): pictures shrunk to screen size (2 px per point) |
| `/html?p=PATH&download=1` | the same document as a download with full-resolution pictures (what `cwk html` writes) |
| `/html?p=PATH#page-N` | the document scrolled to page N: every page is `<section id="page-N">` (ADR 0060) |
| `/file?p=PATH&page=N` | any tab with page N current: the document frame opens at `#page-N`, the PDF at `#page=N`; past the end it clamps to the last page with a notice (ADR 0065) |
| `/file?p=PATH&tab=info` | `cwk info` |
| `/file?p=PATH&tab=text&enc=auto` | `cwk text` with an encoding selector |
| `/file?p=PATH&tab=tables` | every spreadsheet and database as an HTML table (first 1000 rows) plus CSV downloads |
| `/file?p=PATH&tab=pictures` | pictures, previews and bitmaps as PNG in a grid; EPS and undecodable PICT as downloads |
| `/file?p=PATH&tab=pdf` | `cwk pdf` in an `<object>`, with open and download links (`/pdf?p=PATH[&download=1]`) |
| `/office?p=PATH&format=docx\|xlsx&enc=auto` | `cwk docx` / `cwk xlsx` as a download, made on request (ADR 0078); 500 with the reason for XLSX of a document without tables |
| `/file?p=PATH&tab=json` | `cwk json` (raw: `/json?p=PATH`; `&download=1`: `<stem>.json` as an attachment) |
| `/text?p=PATH&enc=auto[&download=1]` | `cwk text` as `text/plain; charset=utf-8` (`<stem>.txt`), the download menu's *plain text* |
| `/file?p=PATH&tab=markdown&enc=auto` | `cwk md` rendered to HTML on the server with its pictures (served by `/asset?step=markdown`), the downloads, and the source in a `<details>` (ADR 0028) |
| `/md?p=PATH&enc=auto[&download=1]` | the Markdown as `text/markdown; charset=utf-8` (`<stem>.md`, picture placeholders; non-HTML policy `default-src 'none'`) |
| `/mdzip?p=PATH&enc=auto` | `<stem>.zip`: `<stem>.md` linking `pictures/<file>` plus those pictures at full resolution (stored ZIP, our own writer) |
| `/asset?p=PATH&step=STEP&name=NAME` | one picture (`STEP` = `pictures`, or `markdown` for the Markdown's pictures) or CSV (`tables`) the conversion produced |
| `/page.svg?p=PATH&n=N&enc=auto` | page N (from 1) as `image/svg+xml`, the page grid's and info pane's thumbnail: the `cwk svg` page with pictures shrunk to their frames, byte for byte the web viewer's `pageSvg` (400 for a missing or bad `n`, 404 past the end) |
| `/info.json?p=PATH&enc=auto` | `{summary, info, file}`: the web viewer's `summaryJson()` and `documentInfo()` (the same `clarisworks_render::viewer_summary_json` / `viewer_info_json`) plus the file's size and date |
| `/media.json?p=PATH` | `{files: [{name, mime, note, url}]}`: the pictures tab's files with their `/asset` URLs (the info pane's Media section) |
| `/assets/app.js` | the static script of the viewer pages (keyboard shortcuts, filter as you type; ADR 0022) |
| `/assets/pages.js`, `/assets/lib/*.js` | the file page's page grid, info pane and pager (ADR 0065): `pages.js` feeds the web viewer's own modules (`web/src/lib/page-nav.js`, `grid.js`, `info-pane.js`, `thumbs.js`, … compiled in) from the three routes above |

File pages have previous/next links in the order of the index, within the current search.
Documents are files ending in `.cwk`, `.cws` or `.cwd` (any case) and any other file whose
bytes 4 to 7 are `BOBO` (most Mac files have no extension); hidden files and folders and
symlinked folders are skipped. On the public corpus all 349 files are listed (274 of them
without a document extension).

The document tab shows the rendered document (`clarisworks_render::render_html`, the same pages
as `cwk html` and `cwk pdf`) in a sandboxed frame with a strict Content-Security-Policy.

## Navigation

- **File page**: a sidebar lists the documents of the file's folder (within the search), the
  current one highlighted; breadcrumbs link each folder to the index opened there; a sticky
  bar holds the tabs, `↑ index`, previous/next and the positions `n / N in folder · i / M all`
  (`found` instead of `all` within a search). Previous/next and the sidebar keep the tab and
  the search (`tab=`, `q=`). Tabs with nothing to show for this document (no spreadsheet or
  database: tables; no picture, bitmap or EPS: pictures) are dashed and not links; the counts
  come from the parsed model, nothing is rendered for them.
- **Back to the index** (`↑ index`, `u`) opens `/?at=PATH#current`: the folders down to the
  file are open, the file is highlighted and scrolled to, and file links keep the tab.
- **Pages grid, info pane, pager** (ADR 0065, the web viewer's, ADR 0060): *pages grid* (`g`)
  covers the tab with every page as a thumbnail and its number (slides for a presentation),
  drawn from `/page.svg` only when its cell scrolls into view, one at a time; click or `Enter`
  opens the page in the document tab (or the PDF when that is the tab), arrows, `Home`, `End`,
  `PageUp` and `PageDown` move, `Esc` or `g` goes back. *info pane* (`i`) opens a side pane
  with the facts (kind, product, pages, page size, margins, encoding, words, characters,
  fonts, pictures, tables, summary fields, file size and date), a Media thumbnail of every
  picture (click: full size from `/asset`; PNG and JPEG shown, others as a label; download
  link) and the page thumbnails (click: that page). The document and PDF tabs get a pager
  (`◀ page N of M ▶`, `n` / `p`). The current page is `?page=N` in the address, written with
  `history.replaceState` (paging adds no history entries; page 1 drops it), and the document
  and PDF tab links carry it. Without JavaScript the buttons stay disabled and `?page=N` still
  opens the frame at that page.
- **Download menu** (*download ▾* in the sticky bar, `d`, on every tab): **PDF (.pdf)**,
  **Word (.docx)**, **Excel (.xlsx)**, **HTML (.html)** (full-resolution pictures),
  **Markdown (.md)**, **plain text (.txt)**, **JSON (.json)**, the web viewer's entries in
  the same order (a test reads `web/src/lib/download-menu.js`), each a link to its route
  (`/pdf`, `/office`, `/html`, `/md`, `/text` with `download=1`, `/json?download=1`) saving
  `<stem>.<ext>` in the page's encoding. Without tables (the dashed tables tab) Excel is
  greyed out with *no tables* and the reason as its tooltip. It is a `<details>` of links, so
  it opens with a click or `Enter` without JavaScript; with it, `d` opens it on what the tab
  shows (HTML on the document tab, PDF on pdf, text, JSON, Markdown; PDF elsewhere), `↑`
  `↓` `Home` `End` move, `Enter` saves, `Esc` or `d` closes it (also a click elsewhere).
- **Index**: folders are collapsible (`<details>`, all open up to 50 documents or during a
  search) with file counts. The search runs on the server (`?q=`, Enter); with JavaScript the
  tree is also filtered as you type (folder counts show `n of N files`).

### Keyboard shortcuts

| Keys | Where | What |
|---|---|---|
| `←` `k` / `→` `j` | file page | previous / next document, same tab and search |
| `1` … `8` | file page | document, info, text, tables, pictures, pdf, json, markdown (nothing on a dashed tab) |
| `g` | file page | pages grid: arrows, `Home`, `End`, `PageUp`, `PageDown` move, `Enter` opens, `Esc` or `g` leaves |
| `i` | file page | info pane (`Esc` closes it) |
| `n` / `p` | file page | next / previous page (document and PDF tabs; `?page=N` follows) |
| `d` | file page | download menu, opened on what the tab shows (`↑` `↓` move, `Enter` saves, `Esc` or `d` closes) |
| `u` `Esc` `Backspace` | file page | back to the index at this file (`Esc` closes the download menu, the grid, then the pane, first) |
| `↓` `j` / `↑` `k` | index | move the highlighted selection through the visible files |
| `Enter` | index | open the selected file |
| `/` | both | focus the search box (`Esc` leaves it, `↓` goes to the first file) |
| `?` | both | show or hide the shortcut help (also the `? keys` link, which works without JavaScript) |

Keys do nothing while the focus is in an input, a select or a text area, or with Ctrl, Alt or
Cmd held. The shortcuts come from `/assets/app.js`, a static file compiled into the binary
(ADR 0022). It only follows the page's own links (`rel=prev`, `rel=next`, `data-nav=up`,
`data-tab`) and reads `data-path` for filtering; file names and document text are never in the
script. Without JavaScript every page works the same through its links; only the shortcuts,
the filter-as-you-type and the sidebar's scroll to the current file are missing.

**The document frame and the keyboard.** The document tab shows `/html` in an `<iframe
sandbox>` without scripts, and `/html` is sent with `Content-Security-Policy: sandbox` (an
opaque origin), so the viewer cannot listen to keys inside it. After a click inside the
document the frame has the keyboard and the shortcuts pause; a yellow hint says so until you
click anywhere outside the frame (or press `Tab` until the focus leaves it). Scrolling the
document with the mouse wheel does not take the focus.

## Conversions and cache

A conversion runs when a tab needs it, parses the document with `Limits::default()` (untrusted
input) and keeps the result in memory, keyed by (path, modification time, size, tab and
encoding); a changed file is converted again. A request waits up to 30 s; after that the page
says the document is still converting, and the result is cached when it is done. At most twice
`--workers` conversions run at once. A panic inside a conversion is caught and shown in the
tab; the server keeps running.

The page grid and info pane need the document laid out: `/page.svg` and `/info.json` share
one layout per (path, modification time, size, encoding), kept for the last 4 documents
(least recently used goes first; requests arriving while it is laid out wait for that one
layout instead of starting another). Each thumbnail is then one page written as SVG, on
demand, so a 300-page document costs the pages looked at.

## Security

- GET and HEAD only; other methods get 405. The request head is limited to 8 KiB (431) and
  10 s; bodies are never read; one request per connection.
- `p=` must be a relative path to a document under the root: `..`, `.`, empty and hidden
  segments, absolute paths, backslashes and control characters are refused (also when
  percent-encoded), and the real path (symlinks resolved) must stay inside the root; anything
  else is 404. Assets are served only if the conversion of that document produced them.
- The markdown preview is pulldown-cmark's HTML of our Markdown, filtered: raw HTML in it
  is shown as text, links survive only as `http`, `https` or `mailto` URLs (written with
  `rel="noopener noreferrer"`), images only when they are pictures of this conversion.
- Every name and text is HTML-escaped. The index page loads one script, `/assets/app.js`,
  the file page also the module `/assets/pages.js` and the web viewer modules it imports
  (all static, compiled in, served only at their exact paths, no inline code; they fetch only
  this server's read-only `/info.json`, `/page.svg` and `/media.json`); `/html`, the untrusted
  document, has no script. The thumbnails are SVG shown through `<img>` from `blob:` URLs (an
  image runs no script and loads nothing). Responses carry `Content-Security-Policy`: on the
  index and file pages `default-src 'none'; script-src 'self'; connect-src 'self'; img-src
  'self' data: blob:; style-src 'unsafe-inline'; frame-src 'self'; object-src 'self'; ...`; on other HTML (`/html`, which adds `sandbox`) the same
  without `script-src`; `default-src 'none'` on the rest (the script included), `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: no-referrer`, `X-Frame-Options: SAMEORIGIN` and `Cache-Control: no-store`.

## As a user service (systemd)

```ini
# ~/.config/systemd/user/cwk-serve.service
[Unit]
Description=cwk serve
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=%h/clarisworks-rs/target/release/cwk serve --root %h/documents --host 127.0.0.1 --port 8640
Restart=on-failure

[Install]
WantedBy=default.target
```

```sh
systemctl --user daemon-reload && systemctl --user enable --now cwk-serve
loginctl enable-linger "$USER"        # keep it running after logout
systemctl --user restart cwk-serve    # after pulling and rebuilding
journalctl --user -u cwk-serve        # logs
```

When binding a VPN address, keep the `network-online` lines (or use `Restart=always` with
`RestartSec=5`) so the address exists when the service starts.

## Tests

`cargo test -p cwk-cli`: unit tests next to each module in `crates/cwk-cli/src/serve/` (path
confinement, escaping, routes on a temporary root of synthetic documents, headers, methods,
bind refusal, panic isolation, cache eviction; `routes_pages_test.rs`: the grid's routes give
the web viewer's exact facts and SVG, bad page numbers, paths outside the root;
`download_menu_test.rs`: the menu's entries match the web viewer's, their routes, Excel
greyed out without tables) and
`tests/serve_cli_test.rs`, which starts the real binary on `127.0.0.1:0` and fetches pages.
Browser tests (`make e2e`, ADR 0053): `crates/e2e/tests/serve_test.rs`, `serve_grid_test.rs`,
`serve_info_test.rs` and `serve_downloads_test.rs` (every menu entry saved with its MIME type,
Excel greyed out, the `d` key) drive a real `cwk serve` on a temporary folder of synthetic documents
(grid cells, clicks and keys, `?page=N` honoured and clamped, info pane facts, media and page
thumbnails, the help).

The earlier Python viewer (`tools/viewer/`, which ran the `cwk` binary per tab) was removed
once `cwk serve` replaced it in deployment (ADR 0019); it is in the git history.
