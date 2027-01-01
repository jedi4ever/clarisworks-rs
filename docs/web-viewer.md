# Static web viewer: `web/`

A single web page that shows ClarisWorks and AppleWorks documents the way `cwk serve` does
([viewer.md](viewer.md)), but with no server: the parser runs in the browser as WebAssembly,
in a Web Worker. Drop files or folders on the page; nothing is uploaded and the page makes no
network request after it has loaded (except the one file a `?src=` link names). Decisions:
[ADR 0032](adrs/0032-static-client-side-web-viewer.md), hosting and embedding
[ADR 0050](adrs/0050-github-pages-viewer-and-embedding.md).

Public copy: **<https://jedi4ever.github.io/clarisworks-rs/>** (GitHub Pages, deployed after
each merge to `main`; see [Hosting](#hosting)). Links to a file, the iframe, the
`<clarisworks-viewer>` element and the postMessage API: [embedding.md](embedding.md).

![The viewer's landing page: what the files are, a drop zone with "choose a file…" and "try a sample", the privacy line](media/web-viewer-landing.png)

## Building and running

```sh
make web                                   # writes web/dist/
cd web/dist && python3 -m http.server 8000 --bind 127.0.0.1
# open http://127.0.0.1:8000/
```

`web/dist/` is a static folder that works at any base path (every asset is addressed relative
to the page or to `import.meta.url`): `/`, or `/clarisworks-rs/` on GitHub Pages. To try the
Pages layout locally, serve a parent folder:

```sh
mkdir -p /tmp/site && ln -sfn "$PWD/web/dist" /tmp/site/clarisworks-rs
python3 -m http.server 8000 --bind 127.0.0.1 --directory /tmp/site
# open http://127.0.0.1:8000/clarisworks-rs/
```

Any web server works (it needs to serve `.wasm` files; with
`application/wasm` the module compiles while it downloads). Opening `index.html` from disk
(`file://`) does not work: browsers refuse module scripts and workers from `file:` URLs.

`make web` runs `scripts/build-web.sh`:

1. `cargo build -p clarisworks-wasm --target wasm32-unknown-unknown --profile wasm-web` (the
   release profile with LTO, one codegen unit and `opt-level = "s"`, defined in the workspace
   `Cargo.toml`);
2. `wasm-bindgen --target web --no-typescript` into `web/dist/pkg/` (the script refuses a
   `wasm-bindgen` whose version differs from the `wasm-bindgen` crate in `Cargo.lock`);
3. `wasm-opt -Oz --strip-debug --strip-producers` when `wasm-opt` is on `PATH` (or `WASM_OPT`
   names it); without it the build still works, the module is 1.8 MB larger;
4. copies `web/src/` (page, style sheet, scripts, `embed.js`) and the synthetic
   `crates/clarisworks/tests/fixtures/sample.cwk` (the *try a sample* file, made by the test
   builder: ADR 0050), and prints every file's size, plain and gzipped.

### Tools, pinned

| Tool | Version | Licence | Install |
|---|---|---|---|
| rustup target | `wasm32-unknown-unknown` | MIT OR Apache-2.0 | `rustup target add wasm32-unknown-unknown` |
| [wasm-bindgen-cli](https://github.com/wasm-bindgen/wasm-bindgen) | the `wasm-bindgen` version in `Cargo.lock` (0.2.131) | MIT OR Apache-2.0 | `cargo install --locked wasm-bindgen-cli --version 0.2.131` |
| [Binaryen](https://github.com/WebAssembly/binaryen) `wasm-opt` (optional) | version_134.a | Apache-2.0 | release tarball, below |

```sh
v=version_134.a; t=binaryen-$v-x86_64-linux.tar.gz
curl -fLO https://github.com/WebAssembly/binaryen/releases/download/$v/$t
echo "1d36402f83ccef82f7d53ed5cc4a1f55b73b4e9e141e469397cdcdc33d46f6dd  $t" | sha256sum -c
mkdir -p ~/.local/binaryen ~/.local/bin && tar xzf $t -C ~/.local/binaryen && rm $t
ln -sf ~/.local/binaryen/binaryen-$v/bin/wasm-opt ~/.local/bin/wasm-opt
```

Node (18 or later) runs the page's unit tests; no npm packages are used.

### Sizes

| File | Bytes | gzip -9 |
|---|---|---|
| `pkg/clarisworks_wasm_bg.wasm` (wasm-web profile + `wasm-opt -Oz`) | 7,227,773 | 3,564,243 |
| `clarisworks_wasm.wasm`, wasm-web profile, no `wasm-opt`, without / with the Word and Excel export (`office` feature, ADR 0078) | 16,244,543 / 17,919,921 | 5,874,397 / 6,304,528 |
| the same without `wasm-opt` | 8,982,688 | |
| the same with the plain release profile, no `wasm-opt` | 9,410,376 | |
| `pkg/clarisworks_wasm.js` (wasm-bindgen glue) | 27,184 | 5,027 |
| page: `index.html`, `style.css`, `app.js`, `worker.js`, `lib/*.js` | 48,303 | 19,949 (file by file) |

4.2 MB of the module are the bundled Liberation fonts the PDF writer embeds (ADR 0016). The
module is fetched and compiled once per page load. The Word and Excel export adds 0.43 MB
gzip (under the 1 MB budget of ADR 0078), so it is compiled in rather than loaded lazily.

## Using it

- **Landing**: with no file open, the page explains what ClarisWorks and AppleWorks files
  are, offers *choose a file…* and *try a sample* (`sample.cwk`, synthetic), says in one line
  that the file never leaves the browser (no upload, no analytics, no cookies) and links the
  repository, GitHub Releases (desktop app, `cwk`) and [embedding.md](embedding.md). Light
  and dark colour schemes follow the system.
- **URL parameters**: `?src=<https URL>`, `view=`, `page=`, `embed=1`
  ([embedding.md](embedding.md)). A file opened from `src` gets a *share / embed* button with
  the link, an iframe snippet and the custom element.
- **Pages** (ADR 0060): the document and pdf tabs have a pager (*◀ page [N] of M ▶*, keys
  `n` / `p`). The current page is in the address as `?page=N` (page 1 drops it; `src`, `view`
  and `embed` stay), written with `history.replaceState`, so paging never adds history entries
  and *Back* leaves the viewer as before. Loading an address with `page=N` opens page N in the
  document view (the frame's `#page-N`: every page of the HTML is `<section id="page-N">`) or
  the PDF (`#page=N`); a page past the end shows the last page and a notice saying so. The
  document frame runs no script, so scrolling inside it does not change the page number; the
  pager, the grid, the pane and the keys do.
- `cwk serve` has the same grid, pane, pager and `?page=N` (ADR 0065): its file page loads
  these modules (`web/src/lib/page-nav.js` and what it imports, plus `pages.css`) from the
  binary and feeds them from server routes instead of the worker.
- **Page grid** (*pages grid* button, key `g`): every page as a thumbnail with its number
  under it, over the tab's content (presentations: one cell per slide). Click or `Enter`
  opens that page in the document view (in the PDF when that is the tab); arrows, `Home`,
  `End`, `PageUp`, `PageDown` move the focus; `Esc` or `g` goes back. Thumbnails are the
  worker's per-page SVG (`pageSvg`, pictures shrunk to their frames) in `<img>` from `blob:`
  URLs, drawn only when their cell scrolls into view (IntersectionObserver), one at a time,
  so a long document costs only the pages looked at; at most 2000 cells are listed.
- **Info pane** (*info pane* button, key `i`, `Esc` or × closes it): beside the document,
  its kind, the product that saved it, pages or slides, page size (with the paper's name) and
  margins, the text encoding, words and characters, the font table's fonts, pictures, tables,
  charts and movies, the stored summary fields (title, author, …), file size and the file's
  date (the format stores no creation or change date); **Media**: a thumbnail of every
  picture the pictures tab offers (PNG and JPEG shown, other formats as a label; click: full
  size in a new tab, *download*); **Pages**: small page thumbnails (the grid's, shared) that
  jump to their page. Closed when the viewer opens (also in embed mode); on screens narrower
  than 900 px it lies over the page instead of narrowing it.
- **Open**: drop files or folders anywhere on the page, or use *open files…* / *open
  folder…*. From a folder, files ending in `.cwk`, `.cws` or `.cwd` (any case) and files
  whose bytes 4 to 7 are `BOBO` (Mac files without extension) are listed; hidden files and
  folders are skipped, as in `cwk serve`. A file picked or dropped on its own is always listed
  (a file that is not ClarisWorks shows the parser's error). The sidebar is sorted by path,
  with a filter box (every word must occur in the path).
- **Tabs** (keys `1` to `8`, as in `cwk serve`): document, info, text, tables, pictures, pdf,
  json, markdown. Tables and pictures are dashed and disabled when the document has none.
  The **encoding** selector (`auto`, Mac Roman, Windows-1252, Shift JIS) applies to the
  document, text, tables, PDF and markdown tabs.
- **Download menu** (*download ▾* in the top bar, key `d`, on every tab, also in embed mode
  and in the desktop app): **PDF (.pdf)**, **Word (.docx)**, **Excel (.xlsx)**, **HTML
  (.html)** (full-resolution pictures), **Markdown (.md)**, **plain text (.txt)**, **JSON
  (.json)**, in that order and with the same labels as `cwk serve`'s menu
  (`web/src/lib/download-menu.js`). Each entry saves `<stem>.<ext>` in the chosen encoding;
  Word and Excel are made when picked (ADR 0078). Excel needs a spreadsheet or database:
  for a document without tables it stays in the list greyed out, saying why (*no tables*,
  and the reason as its tooltip). The menu is a `<details>` disclosure: a click, `Enter` or
  `Space` on *download ▾* opens it; `d` opens it with the focus on what the tab shows (HTML
  on the document tab, PDF on pdf, text, JSON, Markdown; PDF elsewhere), so `d` `Enter`
  saves the tab's own format; `↑` `↓` `Home` `End` move, `Enter` saves, `Esc` or `d`
  closes it, as does a click elsewhere.

| Tab | Shows | Downloads |
|---|---|---|
| document | the document HTML (`render_html`, pictures shrunk to their frames: `HtmlImages::FitToFrame`) in a sandboxed frame; layout warnings | `<stem>.html` with full-resolution pictures (`HtmlImages::Original`) |
| info | header, the encoding `auto` picks, counts of every structure, page size, document summary | (desktop *File > Save As…*: `<stem>-info.json`) |
| text | `cwk text` in the chosen encoding | `<stem>.txt` |
| tables | every spreadsheet and database as a table (first 1000 rows) | `<stem>-sheet<zone>.csv`, `<stem>-db<zone>.csv` (all rows) |
| pictures | PNG and JPEG pictures, preview and bitmaps in a grid with size, format and offset | every file as `cwk images --bitmaps` names it: `.png`, `.jpg`, `.eps`, undecodable `.pct` / `.pdf` / `.bin` |
| pdf | `cwk pdf` in the browser's PDF viewer; layout warnings | `<stem>.pdf`, *open in a new tab* |
| json | `cwk json` (the first 2 MiB on screen) | `<stem>.json` |
| markdown | `cwk md` rendered safely (below), and the source | `<stem>.md` (picture placeholders) |

Every format of the download menu is there on every tab; the table lists the links each tab
adds. Downloads are `blob:` URLs made in the page; they are revoked when another file opens.

### Keyboard shortcuts

| Keys | What |
|---|---|
| `j` `→` / `k` `←` | next / previous file in the (filtered) list, same tab |
| `1` … `8` | document, info, text, tables, pictures, pdf, json, markdown |
| `g` | page grid (arrows move, `Enter` opens a page, `Esc` or `g` goes back) |
| `i` | info pane (`Esc` closes it) |
| `n` / `p` | next / previous page (document and pdf tabs; the address follows) |
| `d` | download menu, opened on what the tab shows (`↑` `↓` move, `Enter` saves, `Esc` or `d` closes) |
| `o` | open files |
| `/` | focus the filter (`Esc` leaves it) |
| `Esc` | closes the help, else the download menu, else the grid, else the pane |
| `?` | show or hide the help (`Esc` closes it; the `? keys` link works without JavaScript) |

Keys do nothing while the focus is in an input or a select, or with Ctrl, Alt or Cmd held.
After a click inside the document frame the frame has the keyboard (it runs no script, so it
cannot pass keys on); a yellow hint says so until the focus leaves the frame.

## Large files, progress, cancel

The page hands the `File` to a module worker (`worker.js`), which reads it, parses it with
`Limits::default()` (`ViewerDocument`, the same caps as `cwk serve`, files up to 512 MiB) and
keeps the parsed document for the tabs. The page stays responsive meanwhile; a bar shows the
step (*reading 100.0 MB*, *parsing*, *rendering pdf*) and the elapsed time, with a *cancel*
button that stops the worker (a new one starts on the next request). A 100 MB file (a corpus
stationery file padded with zeros) opens in about 1.2 s in headless Chromium; the main thread
answered within 3 ms throughout. Each tab is computed once per file and encoding and kept until
another file opens. A panic in the wasm module (a trap) fails that request with its message,
and the worker is replaced.

## Security

The documents are untrusted; the page treats every byte of them as data.

- **Content-Security-Policy** (meta tag): `default-src 'none'; script-src 'self'
  'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self' https:; style-src 'self'
  'unsafe-inline'; img-src blob: data:; object-src blob:; frame-src blob:; base-uri 'none';
  form-action 'none'`. No inline script, no external host. `connect-src 'self'` is for the
  fetch of the wasm module at load time and of `sample.cwk`; `https:` for the one file a
  `?src=` link names (ADR 0050; no credentials or referrer, capped at 512 MiB); `'unsafe-inline'` styles are needed because the
  document frame (a `blob:` URL) inherits the page's policy and the rendered HTML carries its
  own `<style>`. A server should send the same policy as a header (plus `frame-ancestors
  'none'`, which a meta tag cannot set); workers get their policy only from headers.
- **Document tab**: the HTML is shown from a `blob:` URL in `<iframe sandbox="">` (no
  `allow-scripts`, no `allow-same-origin`: an opaque origin with no script, forms or popups).
  It also carries the renderer's own policy (`default-src 'none'; img-src data:; style-src
  'unsafe-inline'`). Links inside the frame are not followed (the frame may only show
  `blob:` documents); the markdown tab and the PDF have working links.
- **Markdown preview**: rendered in the worker with the policy of `cwk serve` (ADR 0028):
  raw HTML in the Markdown is shown as text, links survive only as `http`, `https` and
  `mailto` URLs (`clarisworks_render::safe_url`), images are dropped (their text stays).
  The page then parses the result with `DOMParser` (which runs nothing) and copies only
  allowed elements and attributes into the page (`web/src/lib/safety.js`,
  `sanitize-dom.js`); links get `rel="noopener noreferrer"` and open in a new tab.
- **Everything else** (file names, text, CSV cells, notes) goes into the page through
  `textContent`, never as HTML.
- No storage (cookies, `localStorage`, IndexedDB), no analytics, no fonts or scripts from
  elsewhere.
- **Embedded** (in an iframe): incoming `postMessage` files are checked exactly
  (`lib/messages.js`); outgoing messages carry no document content (`ready`, then `{kind,
  pages}` or `failed` for a file the host sent or named). GitHub Pages cannot send headers,
  so the policy is the meta tag only and the site can be framed anywhere, by design
  ([embedding.md](embedding.md), ADR 0050).

## Tests

- `make test-web` (in `make check`): `node --test web/test/`: the link allow-list (same cases
  as the Rust `safe_url`), HTML escaping, the sanitizer's allow-lists, file selection
  (extensions, `BOBO`, hidden paths), sorting, CSV reading, key bindings, tab facts, the
  engine contract (`engine.js`), the desktop adapter (`native.js`, on and off), URL
  parameters (`params.js`: `http:`/`javascript:` refused, size caps), the remote fetch
  (`remote.js`: no credentials, caps, the CORS message), the postMessage shapes
  (`messages.js`) and the embed script's URLs and snippets (`embed.js`, `share.js`); the page
  in the address, clamping, grid keys and the info pane's facts (`page-url.js`, `facts.js`);
  the download menu's entries, order, Excel rule and keys (`download-menu.js`).
- `make lint-web` (in `make check`): `node --check` on every script.
- `cargo test -p clarisworks-wasm`: `ViewerDocument`'s Rust side (`viewer/`), including the
  markdown preview policy and a corpus spreadsheet and drawing when the corpus is present.
- `make wasm-smoke`: the Node build of the module, including `ViewerDocument`.
- `make e2e` (not in `make check`, it needs Chrome and chromedriver): the page itself in
  headless Chrome, written in Rust (`crates/e2e`, WebDriver; ADR 0053): landing, sample,
  every tab, the help overlay, file input, `?src=`, `embed=1`, the custom element and
  postMessage, downloads (every entry of the download menu from the document tab, Excel
  greyed out without tables, `d` and the menu's keys, in both viewers), `cwk serve`, the page grid, the info pane, `?page=` and the narrow
  layout, no console errors; and the wasm exports in Chrome
  (wasm-bindgen-test). Runs in CI before each Pages deploy. See [testing.md](testing.md).
- By hand (not in `make check`, it needs a browser): `make web`, serve `web/dist` on
  127.0.0.1, open corpus files. Checked in headless Chromium: a letter, a spreadsheet, two
  databases, a drawing, a painting, both Japanese files (Shift JIS detected), the web page
  stationery (21 pictures), 38 files from a folder (every tab, no errors), a 100 MB file,
  a non-ClarisWorks file (error shown), cancel, downloads (CSV, PDF, full HTML), no CSP
  violation.
- Pages and embedding (ADR 0050), headless Chromium against `web/dist` served under
  `/clarisworks-rs/` (plain `http.server`, and local HTTPS servers with and without CORS):
  landing in light and dark, *try a sample* (document and text tabs), `?src=` with
  `view=text`, `view=pdf&page=1`, a CORS-less host (the CORS message), `http:` and a bad
  `view` refused with a note, `embed=1` (no sidebar, *open in full viewer* and *download*),
  the share panel, and a host page on another origin with two `<clarisworks-viewer>`
  elements: one from `src`, one opened with `open()` over postMessage (answered with
  `{kind: "WordProcessing", pages: 1}`). No console error besides the intended CORS block.

## Desktop app

`desktop/` wraps `web/dist` in a Tauri window ([desktop.md](desktop.md), ADR 0043). The page
is the same; two modules make that possible without touching the views:
`web/src/lib/engine.js` is the views' one door to the parser (`open`, `tab`, `cancel`; the
wasm worker today), and `web/src/lib/native.js` routes opened files and saves through the app
when `window.__TAURI__` exists and does nothing in a browser.

## Hosting

`.github/workflows/web.yml` builds `web/dist` (page tests, `make web`) and deploys it to
GitHub Pages at <https://jedi4ever.github.io/clarisworks-rs/> (ADR 0050). It runs only on a
push to `main` that touches `web/`, `crates/`, `Cargo.toml`/`Cargo.lock`,
`scripts/build-web.sh` or the workflow (that is, after a merge), and by hand
(`gh workflow run web.yml --ref main`); never on branch pushes or pull requests. Only the
deploy job has `pages: write` and `id-token: write`.

**Enabling it (once, by the maintainer, after the repository is public):** Settings → Pages →
Build and deployment → Source: **GitHub Actions**, or

```sh
gh api -X POST repos/jedi4ever/clarisworks-rs/pages -f build_type=workflow
```

then run the workflow once (`gh workflow run web.yml --ref main`) or merge a change. Until
Pages is enabled the deploy job fails; the build job still checks that `web/dist` builds.

Elsewhere: copy `web/dist/` to any static host. A host that can send headers should send the
Content-Security-Policy above as a header, plus `frame-ancestors` if the viewer should not be
embeddable there.
