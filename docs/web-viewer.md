# Static web viewer: `web/`

A single web page that shows ClarisWorks and AppleWorks documents the way `cwk serve` does
([viewer.md](viewer.md)), but with no server: the parser runs in the browser as WebAssembly,
in a Web Worker. Drop files or folders on the page; nothing is uploaded and the page makes no
network request after it has loaded. Decisions: [ADR 0032](adrs/0032-static-client-side-web-viewer.md).

## Building and running

```sh
make web                                   # writes web/dist/
cd web/dist && python3 -m http.server 8000 --bind 127.0.0.1
# open http://127.0.0.1:8000/
```

`web/dist/` is a static folder: any web server works (it needs to serve `.wasm` files; with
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
4. copies `web/src/` (page, style sheet, scripts) and prints every file's size, plain and
   gzipped.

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
| the same without `wasm-opt` | 8,982,688 | |
| the same with the plain release profile, no `wasm-opt` | 9,410,376 | |
| `pkg/clarisworks_wasm.js` (wasm-bindgen glue) | 27,184 | 5,027 |
| page: `index.html`, `style.css`, `app.js`, `worker.js`, `lib/*.js` | 48,303 | 19,949 (file by file) |

4.2 MB of the module are the bundled Liberation fonts the PDF writer embeds (ADR 0016). The
module is fetched and compiled once per page load.

## Using it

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

| Tab | Shows | Downloads |
|---|---|---|
| document | the document HTML (`render_html`, pictures shrunk to their frames: `HtmlImages::FitToFrame`) in a sandboxed frame; layout warnings | `<stem>.html` with full-resolution pictures (`HtmlImages::Original`) |
| info | header, the encoding `auto` picks, counts of every structure, page size, document summary | `d`: `<stem>-info.json` |
| text | `cwk text` in the chosen encoding | `<stem>.txt` |
| tables | every spreadsheet and database as a table (first 1000 rows) | `<stem>-sheet<zone>.csv`, `<stem>-db<zone>.csv` (all rows) |
| pictures | PNG and JPEG pictures, preview and bitmaps in a grid with size, format and offset | every file as `cwk images --bitmaps` names it: `.png`, `.jpg`, `.eps`, undecodable `.pct` / `.pdf` / `.bin` |
| pdf | `cwk pdf` in the browser's PDF viewer; layout warnings | `<stem>.pdf`, *open in a new tab* |
| json | `cwk json` (the first 2 MiB on screen) | `<stem>.json` |
| markdown | `cwk md` rendered safely (below), and the source | `<stem>.md` (picture placeholders) |

Downloads are `blob:` URLs made in the page; they are revoked when another file opens.

### Keyboard shortcuts

| Keys | What |
|---|---|
| `j` `→` / `k` `←` | next / previous file in the (filtered) list, same tab |
| `1` … `8` | document, info, text, tables, pictures, pdf, json, markdown |
| `d` | download what the tab shows (full resolution) |
| `o` | open files |
| `/` | focus the filter (`Esc` leaves it) |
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
  'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; style-src 'self'
  'unsafe-inline'; img-src blob: data:; object-src blob:; frame-src blob:; base-uri 'none';
  form-action 'none'`. No inline script, no external host. `connect-src 'self'` is for the
  one fetch of the wasm module at load time; `'unsafe-inline'` styles are needed because the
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

## Tests

- `make test-web` (in `make check`): `node --test web/test/`: the link allow-list (same cases
  as the Rust `safe_url`), HTML escaping, the sanitizer's allow-lists, file selection
  (extensions, `BOBO`, hidden paths), sorting, CSV reading, key bindings, tab facts, the
  engine contract (`engine.js`) and the desktop adapter (`native.js`, on and off).
- `make lint-web` (in `make check`): `node --check` on every script.
- `cargo test -p clarisworks-wasm`: `ViewerDocument`'s Rust side (`viewer/`), including the
  markdown preview policy and a corpus spreadsheet and drawing when the corpus is present.
- `make wasm-smoke`: the Node build of the module, including `ViewerDocument`.
- By hand (not in `make check`, it needs a browser): `make web`, serve `web/dist` on
  127.0.0.1, open corpus files. Checked in headless Chromium: a letter, a spreadsheet, two
  databases, a drawing, a painting, both Japanese files (Shift JIS detected), the web page
  stationery (21 pictures), 38 files from a folder (every tab, no errors), a 100 MB file,
  a non-ClarisWorks file (error shown), cancel, downloads (CSV, PDF, full HTML), no CSP
  violation.

## Desktop app

`desktop/` wraps `web/dist` in a Tauri window ([desktop.md](desktop.md), ADR 0043). The page
is the same; two modules make that possible without touching the views:
`web/src/lib/engine.js` is the views' one door to the parser (`open`, `tab`, `cancel`; the
wasm worker today), and `web/src/lib/native.js` routes opened files and saves through the app
when `window.__TAURI__` exists and does nothing in a browser.

## Hosting

`.github/workflows/web.yml` builds `web/dist` on a pushed `v*` tag (or by hand) and uploads it
as a workflow artifact. It does not publish anything: GitHub Pages is not enabled (the
repository is private, and publishing is the maintainer's decision). To host the viewer, copy
`web/dist/` to any static host and add the Content-Security-Policy above as a header.
