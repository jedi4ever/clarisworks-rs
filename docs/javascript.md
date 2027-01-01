# Using clarisworks-rs from JavaScript (WebAssembly)

The `clarisworks-wasm` crate compiles the parser and the renderers to one WebAssembly module
with JavaScript glue from [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen). It is
what the static web viewer ([web-viewer.md](web-viewer.md)) runs; you can use it in your own
page, worker or Node script. Everything happens locally: bytes in, strings or bytes out, no
network. For Rust, see [library.md](library.md).

> [!NOTE]
> 0.x, not published to npm: build the module from this repository. Names may change
> between versions ([CHANGELOG.md](../CHANGELOG.md)). A test fails when an export is missing
> from this page (`crates/clarisworks-wasm/tests/javascript_doc_test.rs`).

## Building

Needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` at the version of the
`wasm-bindgen` crate in `Cargo.lock` (tools and versions: [web-viewer.md](web-viewer.md)).

| Command | Output | Use |
| --- | --- | --- |
| `make web` | `web/dist/pkg/clarisworks_wasm.js` + `clarisworks_wasm_bg.wasm` (`--target web`, LTO profile `wasm-web`, `wasm-opt -Oz` when installed) | browsers, workers, bundlers that take ES modules |
| `make wasm` | `target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm` (no glue yet) | run `wasm-bindgen` yourself |
| `make wasm-smoke` | `target/wasm-node/` (`--target nodejs`) and a smoke test of every export | Node, CommonJS |

By hand:

```sh
rustup target add wasm32-unknown-unknown
cargo build -p clarisworks-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm
```

The cargo feature `pdf` (default) adds `ViewerDocument`, `renderPdf`, `renderHtml`,
`renderMarkdown` and `renderSvg`; the module is then about 7.2 MB (3.6 MB gzipped), 4.2 MB of it the bundled
fonts. `--no-default-features` builds the parser only (about 0.26 MB): `parseToJson` and
`plainText`.

## Loading

In a browser (an ES module, served over `http:`; `file:` URLs cannot load modules or workers):

```js
import init, { ViewerDocument } from "./pkg/clarisworks_wasm.js";

await init(); // fetches pkg/clarisworks_wasm_bg.wasm next to the glue
const bytes = new Uint8Array(await file.arrayBuffer()); // a File from <input type=file>
const doc = new ViewerDocument(bytes, file.name);
try {
  console.log(doc.text("auto"));
  const pdf = doc.pdf("auto"); // Uint8Array
  const pages = doc.svg("auto"); // one SVG string per page
} finally {
  doc.free();
}
```

`init()` also takes a URL, a `Response` or a compiled `WebAssembly.Module` (the viewer
compiles once on the page and sends the module to its worker: `init({ module_or_path: module })`).

In Node (the `--target nodejs` build loads the module synchronously):

```js
const cwk = require("./target/wasm-node/clarisworks_wasm.js");
const bytes = require("node:fs").readFileSync("letter.cwk");
console.log(cwk.plainText(bytes, "auto"));
```

## `ViewerDocument`: the way to use the module

Open a file once, then ask the document for each output: parsed once under
`Limits::default()`, rendered on demand. This is the object API the web viewer's worker uses,
and the one to reach for whenever you need more than one output of a file. `encoding` is
`"auto"` (detect per document), `"mac-roman"`, `"windows-1252"` or `"shift-jis"`. Requires
feature `pdf`. Call `free()` when done; the parsed document lives in wasm memory, not in the
JavaScript heap.

| Member | Returns | Notes |
| --- | --- | --- |
| `new ViewerDocument(bytes, name)` | `ViewerDocument` | `name` is the file name (download names derive from it); throws the parse error or the limit passed |
| `ViewerDocument.maxFileBytes()` | `number` | the largest file the constructor accepts (512 MiB); check `file.size` before reading the file |
| `setClock(year, month, day, hour, minute, second)` | — | the local time date and time fields show (month 1–12); without it they stay empty |
| `summaryJson()` | `string` | JSON: generation, kind, `detected_encoding`, counts of every structure, page setup, summary fields |
| `json()` | `string` | the whole model, as `parseToJson` |
| `text(encoding)` | `string` | as `plainText` |
| `html(encoding, screen)` | `string` | as `renderHtml`; `screen = true` shrinks pictures to their frames (on-screen display only, never for a download) |
| `markdown(encoding)` | `string` | as `renderMarkdown` |
| `markdownPreview(encoding)` | `string` | the Markdown as HTML that is safe to insert: raw HTML shown as text, only `http`/`https`/`mailto` links, no images |
| `pdf(encoding)` | `Uint8Array` | the PDF, with the clock from `setClock` |
| `docx(encoding)` | `Uint8Array` | the document as a Word file, as `cwk docx` (ADR 0078), with the clock from `setClock` |
| `xlsx(encoding)` | `Uint8Array` | the spreadsheets and databases as an Excel workbook, as `cwk xlsx`; throws for a document without tables |
| `svg(encoding)` | `string[]` | one SVG document per laid-out page, as `cwk svg` |
| `pageCount(encoding)` | `number` | how many pages the document view, the PDF and `svg` have; lays the document out once and keeps that layout (per encoding) for `pageSvg` and `html(encoding, true)` |
| `pageSvg(encoding, page)` | `string` | page `page` (from 1) as one SVG document with pictures shrunk to their frames: thumbnails for the screen (the web viewer's page grid, ADR 0060); throws for a page out of range |
| `documentInfo(encoding)` | `string` | JSON: `pages`, `version` (e.g. `AppleWorks 6`), `fonts` (the font table's names), `words`, `characters` (of the plain text), `charts`, `movies`, `slides` and `masters` (presentations, else `null`) |
| `pdfWarnings(encoding)` | `string[]` | what the layout could not show faithfully |
| `tables(encoding)` | `ViewerFile[]` | every spreadsheet, then every database, as CSV |
| `pictures()` | `ViewerFile[]` | pictures, the saved preview, bitmaps and EPS programs at full resolution (PNG, JPEG or as stored) |

`ViewerFile` has four read-only properties: `.name` (download name), `.mime`, `.note` (size,
format and offset; empty for tables) and `.bytes` (a `Uint8Array` copy). Free each one after copying what you need, as `web/src/worker.js`
does.

```js
const doc = new ViewerDocument(bytes, file.name);
try {
  const now = new Date();
  doc.setClock(now.getFullYear(), now.getMonth() + 1, now.getDate(), now.getHours(), now.getMinutes(), now.getSeconds());
  const info = JSON.parse(doc.summaryJson());
  const page = doc.html("auto", true); // for the screen
  const download = doc.html("auto", false); // what the user saves
} finally {
  doc.free();
}
```

## One-shot functions

Conveniences for a single output: each takes the whole file as a `Uint8Array` and parses it
again on every call. `encoding` as for `ViewerDocument`. On failure they throw an `Error` whose message is the parser's (for example `file is truncated: needs 8 bytes, has 3`,
`missing the BOBO signature`) or `unknown encoding 'x'`.

| Function | Returns | Notes |
| --- | --- | --- |
| `parseToJson(bytes)` | `string` | the document model as pretty JSON, as `cwk json` |
| `plainText(bytes, encoding)` | `string` | body text in reading order, as `cwk text` |
| `renderPdf(bytes, encoding)` | `Uint8Array` | the PDF, as `cwk pdf`; feature `pdf` |
| `renderHtml(bytes, encoding)` | `string` | one self-contained HTML page, no script, full-resolution pictures as `data:` URIs; show it in `<iframe sandbox srcdoc>` or a blob URL; feature `pdf` |
| `renderMarkdown(bytes, encoding)` | `string` | CommonMark + GFM in reading order, `\[picture N\]` placeholders; feature `pdf` |
| `renderSvg(bytes, encoding)` | `string[]` | one SVG document per laid-out page (the pages of `renderPdf`), as `cwk svg`; feature `pdf` |

These parse under the same safety limits as `ViewerDocument` (`Limits::default()`), but parse
again on every call; to show several outputs of one file, use `ViewerDocument`.

## Workers, memory and size

- Run the module in a Web Worker so a large file never blocks the page:
  [web/src/worker.js](../web/src/worker.js) holds one `ViewerDocument` and answers
  `{op: "open"}` and `{op: "tab"}` messages; [web/src/lib/worker-client.js](../web/src/lib/worker-client.js)
  is the page side. Transfer returned `Uint8Array` buffers (`postMessage(result, [bytes.buffer])`)
  instead of copying them.
- wasm32 memory is at most 4 GiB and only grows. The input is copied into wasm memory, the
  model and the output come on top; a 100 MB photo-heavy document needs several times that.
  The worker can be replaced to give memory back.
- A Rust panic becomes a `RuntimeError` ("unreachable") and leaves the instance unusable.
  Bad input should never panic (the parser is fuzzed); if it happens, drop the instance or
  worker and start a new one, as the viewer does, and report the file.

## Safety

The limits are those of the Rust library ([library.md](library.md#safety-with-untrusted-files)):
512 MiB per file and caps on structures. HTML output carries no script and its own
Content-Security-Policy (`default-src 'none'; img-src data:; style-src 'unsafe-inline'`);
show it in a sandboxed iframe. Links to anything but `http`, `https` and `mailto` stay text.
