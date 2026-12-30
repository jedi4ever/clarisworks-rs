# 0032. A static, client-side web viewer: one page, a module worker, the wasm module

Status: accepted (2026-12-29). Hosting and `connect-src` amended by
[ADR 0050](0050-github-pages-viewer-and-embedding.md) (GitHub Pages, `?src=`, embedding).

## Context

`cwk serve` (ADR 0019, 0022) shows documents in a browser, but it needs the `cwk` binary
running on a machine that has the files. People who only want to look at an old ClarisWorks
file would rather open a web page and drop the file on it, and they want to be sure the file
does not leave their computer. The parser already builds for `wasm32-unknown-unknown`
(`clarisworks-wasm`, with PDF, HTML and Markdown behind the `pdf` feature).

The existing exports take the file's bytes on every call, so each tab would parse the file
again; tables, pictures and the info facts had no export at all (they live in the CLI); and
a 100 MB photo document parsed on the page's thread would freeze it.

## Decision

1. **One static folder, `web/dist/`**, built by `make web` (`scripts/build-web.sh`): an HTML
   page, a style sheet, ES-module scripts, a module worker, and the wasm module with its
   `wasm-bindgen --target web` glue. No framework, no npm dependency, no bundler, no CDN,
   no web fonts, no analytics, no storage. Sources in `web/src/`, tests in `web/test/`.
2. **Parse once, in a worker.** A new export, `ViewerDocument` (`clarisworks-wasm`,
   `viewer/` + `viewer_bindings.rs`), parses with `Limits::default()` and answers each tab:
   `summaryJson`, `json`, `text`, `html(encoding, screen)`, `markdown`, `markdownPreview`,
   `pdf`, `pdfWarnings`, `tables`, `pictures` (files as `ViewerFile`: name, MIME, note, bytes),
   `setClock` (date fields show the page's local time, ADR 0024) and `maxFileBytes`. The
   worker holds the one open document; byte results are transferred, not copied. The page
   fetches and compiles the module once while loading and hands the compiled
   `WebAssembly.Module` to each worker, so a cancelled or trapped worker is replaced without
   a download.
3. **Screen and download differ only where `cwk serve` differs.** The document tab uses
   `HtmlImages::FitToFrame`; the HTML download, the pictures and the CSV files keep every
   pixel and row.
4. **Same policies as `cwk serve`.** File selection (extension or `BOBO`, hidden paths
   skipped), tab order and keys `1`–`8`, `j`/`k`, `?`, the markdown link allow-list
   (`safe_url`), raw HTML in Markdown shown as text. The tables, pictures and info logic is
   rewritten small in the wasm crate (it lives in the CLI, which does not build for wasm).
5. **Untrusted content never runs.** A strict meta CSP (`script-src 'self'
   'wasm-unsafe-eval'`, no inline script, `object-src blob:`, `frame-src blob:`, `img-src
   blob: data:`, `default-src 'none'`); the document in `<iframe sandbox="">` from a `blob:`
   URL; the markdown preview filtered twice (in Rust while rendering, then by an
   element/attribute allow-list on a `DOMParser` tree); all other text through
   `textContent`.
6. **A smaller module.** A `wasm-web` cargo profile (release + LTO, one codegen unit,
   `opt-level = "s"`) and `wasm-opt -Oz` when installed: 9.41 MB → 8.98 MB → 7.23 MB (3.56 MB
   gzipped). The fonts are 4.2 MB of it.
7. **Gates.** `make check` runs only what is cheap: `node --check` on every script and
   `node --test web/test/` (Node's own runner). The wasm build (about 2.5 minutes) is not in
   `make check`; `make web` and a browser check are done by hand, and a tag-triggered
   workflow builds `web/dist` as an artifact. GitHub Pages is not enabled: the repository is
   private and publishing is the maintainer's decision.

## Alternatives

- **Call the existing per-call exports (`renderHtml(bytes, …)`).** Simple, but every tab and
  every encoding change parses the whole file again; with a 100 MB file that is a second or
  more per click, and tables/pictures/info would still be missing.
- **Parse on the page's thread.** Freezes the page for the length of a parse or a PDF render.
- **`srcdoc` for the document frame.** Works too, but puts the whole HTML (megabytes of
  `data:` pictures) into an attribute; a `blob:` URL is cheaper and is revoked with the file.
- **Markdown to HTML in JavaScript** (a library such as markdown-it, or our own). A new
  dependency or a second Markdown parser; pulldown-cmark is already in the tree (pinned,
  MIT) and `cwk serve` uses it with the same policy.
- **wasm-pack.** Adds a tool and a `package.json` it writes; `wasm-bindgen-cli`, pinned to the
  lock file, is all the build needs.
- **A bundler / TypeScript.** Not needed for about 1,100 lines of modules; the browser loads
  ES modules directly and `node --test` tests them as they are.

## Consequences

- The page works offline once loaded and can be hosted on any static host; nothing is
  uploaded, which the page says.
- The pictures, tables and info code exists twice (CLI and wasm crate, about 150 lines);
  moving it into a shared crate is a later refactor.
- The viewer needs module workers (Chrome 80, Safari 15, Firefox 114 or later) and cannot
  be opened from `file://`.
- Links inside the document frame are not followed (the frame may show only `blob:`
  documents); the markdown tab and the PDF have working links. The markdown preview shows
  picture placeholders, not the pictures (`cwk serve` shows them).
