# clarisworks-rs

A Rust parser for **ClarisWorks and AppleWorks 5/6** documents (`.cwk`, `.cws`, creator `BOBO`),
with a CLI and a WebAssembly build.

The format was never published. This is a clean, from-scratch parser (not a port): format facts
come from published notes, black-box observation of [libmwaw](https://sourceforge.net/projects/libmwaw/)
and byte experiments, and every step is checked against libmwaw's output on 349 sample files.

- How it works: [docs/HOW-IT-WORKS.md](docs/HOW-IT-WORKS.md)
- What did not work: [docs/DEAD-ENDS.md](docs/DEAD-ENDS.md)
- Format notes: [docs/format/](docs/format/README.md)
- Roadmap: [docs/specs/roadmap.md](docs/specs/roadmap.md)

```text
 .cwk bytes ──> header ──> DSET text frames ──> Document (JSON / plain text)
                               │
          libmwaw mwaw2text ───┴──> differential report (reports/differential.md)
```

## Status (v0.2)

| Area | State |
|---|---|
| Header: generation (CW1–AW6) and document kind | done |
| Text frames: body, headers, footers, footnotes, text boxes; the saved page columns (`stored_columns`) | done |
| Character runs (font id, face, size) | done |
| Encodings: Mac Roman, Windows-1252, Shift-JIS (detected, or chosen by caller) | done |
| Tokens: footnotes, mail-merge fields, page-number fields, inline graphics | done |
| Pictures: embedded PICT and the saved preview, exported as PNG or PICT; QuickTime images (TIFF, raw, JPEG; `.jpg`) | done |
| Graphics zones: shapes, polygons, pictures, styles, frames; page placement; reading order | done |
| Drawings and page layouts as SVG (`cwk svg`) | done (text wrapping estimated) |
| Painting bitmaps (PNG) and embedded EPS (`.eps`) | done |
| Fuzzing: cargo-fuzz target + stable mutation test | done |
| Spreadsheets and databases: cells, formulas, saved results, fields, records, CSV export | done |
| Spreadsheet cell formats (currency, percent, dates, times…), alignment, fonts, column widths, row heights | done |
| Document summary (title, author, keywords) in `cwk info`, PDF and HTML metadata; list labels; date/time fields | done |
| PDF rendering (`cwk pdf`, `renderPdf`): body text, headers/footers with page numbers, pictures, page setup, fonts, colours, rulers, footnote marks, merge fields; spreadsheet/database documents as tables; paintings; placed frames, shapes and paint frames from the graphics layout; page breaks where AppleWorks saved them (ADR 0029) | done |
| HTML rendering (`cwk html`, `renderHtml`): the PDF's pages as one self-contained HTML file, real text | done |
| Markdown export (`cwk md`, `renderMarkdown`, serve tab): CommonMark + GFM in reading order: emphasis, headings (named styles + guess), lists, footnotes, pipe tables, links, pictures linked or embedded and placed near their text | done (349/349 corpus files; 1367/1367 private documents) |
| Links and bookmarks (`MARK` zone): PDF link annotations, named destinations and outline; HTML and Markdown links (http/https/mailto only) | done (49 public files; none in the private set) |
| Web viewer `cwk serve`: browse a folder in a browser (document, info, text, tables, pictures, PDF, JSON), converted in process | done |
| Fill and line patterns as tiles, rotated shapes, QuickTime PDF pictures, table cell wrap, condensed / extended / double-underlined / outline / shadow text in PDF and HTML (ADR 0030) | done |
| Charts, text wrap around objects | planned |
| Page setup, font names (+ encoding hint), colours, paragraph rulers, named styles | done (model; 341/345 page setups match libmwaw) |

Differential results on the corpus: **287 of 346 files have the same text as libmwaw** (all 154
word-processing files, 95 of 99 drawings, the spreadsheet and database grids that match) — see
[reports/differential.md](reports/differential.md) (text), [reports/tables.md](reports/tables.md)
(CSV) and [reports/images.md](reports/images.md). Spreadsheet and database documents' text is
their tab-separated grid.

## Quick start

```sh
cargo build --release -p cwk-cli
./target/release/cwk info letter.cwk
./target/release/cwk text letter.cwk                     # encoding detected; or --encoding mac-roman
./target/release/cwk info letter.cwk          # kind, frames, page size, margins, fonts, rulers
./target/release/cwk text --encoding mac-roman letter.cwk
./target/release/cwk json letter.cwk
./target/release/cwk images --out pictures letter.cwk     # PNG; --format pict keeps the originals
./target/release/cwk svg --out pages letter.cwk           # one SVG per page
./target/release/cwk table budget.cws > budget.csv        # first table as CSV; --out DIR writes all
./target/release/cwk pdf --out letter.pdf letter.cwk      # PDF, no external programs needed
CWK_NOW=2026-07-03T09:05 ./target/release/cwk pdf letter.cwk   # fixed date for date/time fields
./target/release/cwk html letter.cwk                      # letter.html: same pages, open in a browser
./target/release/cwk md --out export/ letter.cwk          # export/letter.md + its pictures
./target/release/cwk serve --root old-docs --port 8640    # browse a folder at http://127.0.0.1:8640/
```

`cwk table` prints the document's own spreadsheet or database as CSV: shown values (formula
results), exact numbers, database dates as `YYYY-MM-DD`, and the real field names as the header
line. With `--out DIR` it writes every table, including spreadsheet frames, as
`<name>-sheet<zone>.csv` / `<name>-db<zone>.csv`. On the corpus 90 of 92 tables have the same
cells as libmwaw's `mwaw2csv` (see [reports/tables.md](reports/tables.md)).

`cwk svg` writes `<name>-page-<n>.svg`: shapes with their line and fill colours, polygons and
curves, text frames with their text, embedded pictures as PNG.

`cwk images` writes `<name>-picture-<n>.png` for every embedded picture and
`<name>-preview.png` for the thumbnail the application saved (skip it with `--no-preview`).
Painting bitmaps become `<name>-bitmap-<n>.png` and embedded EPS graphics
`<name>-eps-<n>.eps` (copied unchanged).
Pictures the PNG decoder cannot handle are written as `.pct` instead, and the output says so.
QuickTime JPEG pictures (AppleWorks 6 photos) are written as `.jpg` as stored; QuickTime images
with a codec we do not decode keep their data (`.pdf`, `.bin`) with a note.
On the corpus: 182 pictures (175 as PNG), 594 bitmaps and 2 EPS programs; every picture libmwaw
extracts is found (see [reports/images.md](reports/images.md)). The 7 PICT fallbacks are an
upstream decoder bug ([docs/learnings/oxideav-pict-bug.md](docs/learnings/oxideav-pict-bug.md)).

`cwk pdf` lays the document out itself (pure Rust, bundled Liberation fonts) and writes
`<name>.pdf`, or `--out FILE`; it warns about pictures it could not decode. It uses the
document's page size, margins, fonts, colours and paragraph formats; spreadsheets and
databases print as tables. Text boxes and drawings are not placed yet
(see [docs/specs/pdf-rendering.md](docs/specs/pdf-rendering.md)). Characters outside the
fonts (CJK) are drawn as boxes.

`cwk html [--out FILE] [--encoding ...]` writes the same pages as one self-contained
`<name>.html`: fixed-size page boxes with real, selectable text, pictures inline as PNG, shapes
as SVG; no script, no external files, and a Content-Security-Policy that blocks everything else
([ADR 0018](docs/adrs/0018-html-as-a-second-writer.md)). CJK text stays text here.

`cwk md [--out FILE|DIR] [--images DIR|--no-images] [--embed] [--html-inline]
[--no-heading-guess] [--headers] [--front-matter] <file>` writes CommonMark with GFM tables,
footnotes and strike-through, in reading order (not page layout): bold, italic and
strike-through, headings from heading styles or (switchable) short bold larger lines, lists
from typed bullets and numbers, footnotes as `[^n]`, spreadsheets and databases as pipe
tables, pictures as links to the files `cwk images` writes (full resolution), `data:` URIs
(`--embed`) or placeholders. Without `--out` it prints to stdout. Mapping and options:
[docs/specs/markdown.md](docs/specs/markdown.md) ([ADR 0026](docs/adrs/0026-markdown-reading-order-writer.md)).

`cwk serve` serves a folder to a browser: a searchable folder tree (files without an
extension are recognised by their header), and per document the tabs document, info, text
(with an encoding selector), tables, pictures, pdf, json and markdown (rendered with its pictures,
plus `.md` and `.zip` downloads). Conversions run in process with
the untrusted-input limits and are cached in memory. File pages have a folder sidebar,
breadcrumbs and previous/next links that keep the tab; keyboard shortcuts (`←`/`→`, `1`–`8`,
`u`, `/`, `?`) come from one small embedded script and everything also works without
JavaScript (ADR 0022). It binds `127.0.0.1` by default and
refuses every interface without `--allow-any-host`; there is no login. Options, routes and the
security rules: [docs/viewer.md](docs/viewer.md).

To extract every picture from a folder of old documents:

```sh
for f in old-docs/*; do cwk images --out pictures "$f"; done
```

Library:

```rust
let bytes = std::fs::read("letter.cwk")?;
let doc = clarisworks::parse(&bytes)?; // trusted input
let doc = clarisworks::parse_with(&bytes, &clarisworks::Limits::default())?; // untrusted input
println!("{:?} {}", doc.header.kind, doc.plain_text(doc.detect_encoding()));
```

WebAssembly: `make wasm`, then `wasm-bindgen --target web` on
`target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm`. Exports `parseToJson(bytes)`,
`plainText(bytes, encoding)` and `renderPdf(bytes, encoding)` (a `Uint8Array`; `encoding`:
`auto`, `mac-roman`, `windows-1252` or `shift-jis`). With
`renderPdf` the module is 7.5 MB (3.3 MB gzipped, mostly fonts); build with
`--no-default-features` for the 0.26 MB parser-only module.

### In the browser, without a server

`make web` builds `web/dist/`, a static page that shows documents the way `cwk serve` does:
drop files or folders on it and see the document, info, text, tables, pictures, PDF, JSON and
Markdown, with the same keyboard shortcuts. Everything runs in the browser tab (the parser
as WebAssembly in a Web Worker); nothing is uploaded and the page makes no network request
after loading. Serve the folder with any static server, for example
`cd web/dist && python3 -m http.server 8000 --bind 127.0.0.1`. Details, sizes and the security
model: [docs/web-viewer.md](docs/web-viewer.md) (ADR 0032).

### On a Mac

Download `cwk-<version>-macos-universal.tar.gz` (Apple Silicon and Intel, macOS 11 or later), then:

```sh
tar xzf cwk-*-macos-universal.tar.gz && cd cwk-*-macos-universal
xattr -d com.apple.quarantine cwk   # the binary is ad-hoc signed, not notarised
./cwk info letter.cwk
```

To build it on the Mac instead: install rustup and `xcode-select --install`, then
`cargo build --release -p cwk-cli`. To build the Mac binary from Linux: `make macos`
(needs Zig and cargo-zigbuild; see [docs/building.md](docs/building.md), ADR 0020).

## Development

```sh
make check          # all formatters, linters, the 200-line limit and every test (see Linting)
make corpus oracle  # fetch the sample files and libmwaw's text for them (not committed)
tools/corpus/make_csv_oracle.py  # libmwaw's CSV for every table document (corpus/oracle-csv/)
make differential   # compare text, pictures, tables with libmwaw: reports/*.md
make fuzz           # cargo-fuzz on parse (nightly + cargo-fuzz; docs/fuzzing.md)
make coverage       # needs scripts/build-libmwaw-debug.sh; writes reports/coverage.md
make deny           # licences/advisories/sources of dependencies (needs cargo-deny; deny.toml)
make msrv           # build with the rust-version in Cargo.toml (needs rustup)
make ksy-check      # docs/format/clarisworks.ksy vs the corpus (needs Java, Kaitai compiler, uv)
make macos          # universal macOS binary from Linux into target/dist/ (docs/building.md)
make dist-linux     # static x86_64 Linux (musl) binary into target/dist/
make pdf-smoke      # renders five corpus files with cwk pdf (checks text with pdftotext)
cargo run -q -p cwk-cli -- serve --root DIR  # web viewer (docs/viewer.md)
```

Private test files (never in git) can be surveyed with
`tools/survey/survey.py --cwk target/release/cwk --log OUTSIDE_REPO.jsonl DIR`: it runs every
`cwk` command on every file and prints totals only (exit codes, panics, slowest run, pages).

### Linting

| Language | Tools | Config | Make target |
|---|---|---|---|
| Rust | `rustfmt`, `clippy` with `all` + `pedantic`, warnings are errors, `unsafe` forbidden | `rustfmt.toml`, `clippy.toml`, `[workspace.lints]` in `Cargo.toml` | `fmt`, `lint` |
| Python (tools, scripts) | `ruff check` (E, F, W, I, B, UP, N, SIM, PL) and `ruff format` | `ruff.toml` | `lint-python` |
| Shell, hooks | `shellcheck`; `node --check` for the WASM smoke script | defaults | `lint-shell` |
| Markdown | `pymarkdown` (line length, duplicate headings, inline HTML allowed) | flags in `Makefile` | `lint-md` |

`ruff` and `pymarkdown` run through `uvx`, so only `uv`, `shellcheck` and Node are needed.
Lint exceptions are local and commented (`#[allow(...)]` with the reason), never global.

Hooks live in `.githooks/` (`git config core.hooksPath .githooks`). Conventions for humans and
agents: [AGENTS.md](AGENTS.md). Decisions: [docs/adrs/](docs/adrs/README.md).

## Layout

| Path | What |
|---|---|
| `crates/clarisworks` | the parser library |
| `crates/cwk-cli` | `cwk` command-line tool |
| `crates/clarisworks-pdf` | PDF renderer: layout model, pagination, fonts (Liberation, OFL 1.1) |
| `crates/clarisworks-wasm` | WebAssembly bindings |
| `web` | static client-side viewer: page, worker, scripts and their tests (`make web`) |
| `crates/differential` | `cwk-differential`: compares with libmwaw over the corpus |
| `tools/corpus` | fetches the public sample files and libmwaw's text for them |
| `tools/coverage` | reads libmwaw debug dumps into `reports/coverage.md` |
| `tools/research` | one-off helpers used while working out the format |
| `docs/` | how it works, dead ends, format notes, ADRs, specs, learnings |

## License

MIT OR Apache-2.0, at your option (see [ADR 0006](docs/adrs/0006-license-mit-or-apache.md)).
The bundled Liberation fonts in `crates/clarisworks-pdf/fonts/` are under the SIL Open Font
License 1.1 (licence text alongside them; [ADR 0016](docs/adrs/0016-pdf-rendering.md)).
