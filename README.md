# clarisworks-rs

Open old **ClarisWorks and AppleWorks** documents (`.cwk`, `.cws`, or no extension) without
AppleWorks, LibreOffice or a Mac: read them as text, JSON, CSV, pictures, PDF, HTML or
Markdown, from the command line, a browser, or Rust and JavaScript code.

> [!CAUTION]
> **This project was written by AI agents** (Claude, directed and reviewed by a human), code,
> tests and docs alike. It is tested heavily (see [How we know it works](#how-we-know-it-works)),
> but it has not had a line-by-line human review. Treat the output as a good conversion, not a
> certified copy: keep your original files, check important documents by eye, and do not rely
> on it alone where exact content matters (legal, archival, financial).

## What it does

ClarisWorks (1991) and AppleWorks 5/6 (until 2007) saved word processing, drawings, paintings,
spreadsheets, databases and presentations in one undocumented format. Today nothing from Apple
opens them, and LibreOffice (through libmwaw) converts text but loses most layout, drawings and
pictures. This parser was written from scratch (not a port) and lays the pages out itself.

| You have | You get |
|---|---|
| A letter, report or newsletter | PDF or HTML with its fonts, pictures, columns, headers and footers; plain text; Markdown |
| A drawing or page layout | PDF or one SVG per page |
| A spreadsheet or database | CSV with real field names and shown values; a PDF table |
| Photos and pictures inside documents | every picture as PNG or JPEG at full resolution, including QuickTime-compressed ones |
| A folder of old files | a local web viewer to browse them all, or a batch loop |

## Quick start

```sh
cargo build --release -p cwk-cli          # Rust 1.95+; produces target/release/cwk
cwk=target/release/cwk

$cwk info letter.cwk                      # kind, version, pages, fonts, summary
$cwk pdf letter.cwk                       # letter.pdf (no external programs)
$cwk text letter.cwk                      # plain text (encoding detected)
$cwk md --out export/ letter.cwk          # export/letter.md + its pictures
$cwk images --out pictures letter.cwk     # every picture, full resolution
$cwk table budget.cws > budget.csv        # spreadsheet or database as CSV
$cwk serve --root old-docs                # browse a folder at http://127.0.0.1:8640/
```

Convert a whole folder:

```sh
for f in old-docs/*; do target/release/cwk pdf --out "pdf/$(basename "$f").pdf" "$f"; done
```

## Ways to use it

| Interface | How | Details |
|---|---|---|
| **CLI** `cwk` | `info`, `text`, `json`, `images`, `svg`, `table`, `pdf`, `html`, `md`, `serve` (run `cwk` for options) | below |
| **Local web viewer** `cwk serve` | searchable folder tree; per document: page view, info, text, tables, pictures, PDF, JSON, Markdown; keyboard shortcuts (`←`/`→`, `1`–`8`, `/`, `?`) | [docs/viewer.md](docs/viewer.md) |
| **Browser only, no server** | `make web` → `web/dist/`; drop files on the page; everything runs in the tab, nothing is uploaded | [docs/web-viewer.md](docs/web-viewer.md) |
| **Rust library** | `clarisworks::parse_with(&bytes, &Limits::default())` | [below](#library) |
| **WebAssembly** | `make wasm`; `parseToJson`, `plainText`, `renderPdf`, `renderHtml`, `renderMarkdown`, `ViewerDocument` | [below](#webassembly) |

### Command notes

- **`pdf` / `html`**: pages laid out with the document's page size, margins, fonts (bundled
  Liberation fonts), colours, rulers, columns, text wrap, pictures, shapes and page breaks where
  AppleWorks saved them. HTML is one self-contained file with real, selectable text and no script.
  Date fields show the conversion time; set `CWK_NOW=2026-07-03T09:05` for reproducible output.
- **`images`**: `<name>-picture-<n>.png`, stored JPEGs as `.jpg`, paintings as PNG, EPS copied
  as is, the saved thumbnail as `<name>-preview.png` (`--no-preview` skips it). Pictures that
  cannot be decoded are kept in their original form (`.pct`, `.bin`) with a note.
- **`table`**: the document's spreadsheet or database: formula results, formatted numbers and
  dates, the real field names as header. `--out DIR` writes every table in the document.
- **`md`**: CommonMark + GFM in reading order: headings, emphasis, lists, footnotes, tables,
  links, pictures (linked, `--embed`ded, or placeholders). Spec: [docs/specs/markdown.md](docs/specs/markdown.md).
- **`serve`**: binds `127.0.0.1` only (other interfaces need `--allow-any-host`); no login, so
  keep it local. Pictures are shrunk for on-screen viewing only; downloads are full resolution.
- **Encodings**: Mac Roman, Windows-1252 and Shift-JIS (Japanese), detected or forced with
  `--encoding`. PDF draws characters outside its fonts (CJK) as boxes; HTML and text keep them.

### Library

```rust
let bytes = std::fs::read("letter.cwk")?;
let doc = clarisworks::parse_with(&bytes, &clarisworks::Limits::default())?; // untrusted input
println!("{:?} {}", doc.header.kind, doc.plain_text(doc.detect_encoding()));
let pdf = clarisworks_pdf::render_pdf(&doc, doc.detect_encoding())?;
```

`parse_with` bounds every read and allocation (untrusted files are fuzzed); `parse` skips the
limits for trusted input. No `unsafe` code.

### WebAssembly

`make wasm`, then `wasm-bindgen --target web target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm`.
The full module is about 7 MB (3.6 MB gzipped, mostly fonts); `--no-default-features` gives a
0.26 MB parser-only module.

### Other platforms

- **Static Linux binary**: `make dist-linux` (musl, into `target/dist/`).
- **macOS universal binary** from Linux: `make macos` (needs Zig + cargo-zigbuild). On a Mac:
  install rustup and `xcode-select --install`, then `cargo build --release -p cwk-cli`. An
  ad-hoc signed binary needs `xattr -d com.apple.quarantine cwk` once. See [docs/building.md](docs/building.md).

## Status

| Area | State |
|---|---|
| All generations: ClarisWorks 1–5, AppleWorks 5–6, Mac and Windows | done |
| Word processing: text, styles, rulers, tabs, lists, columns, sections, headers/footers, footnotes, fields, links | done |
| Pictures: PICT (incl. high-resolution), QuickTime JPEG/TIFF, paintings, EPS, thumbnails | done |
| Drawings and page layouts: shapes, text boxes, groups, patterns, gradients, arrows, wrap | done |
| Spreadsheets and databases: cells, formulas and results, number/date formats, fields, records | done |
| Document summary (title, author, keywords), page setup | done |
| Charts | partial (frames and shapes; no chart drawing) |
| Database form layouts and reports; AppleWorks 6 presentations | not yet |

Feature-by-feature comparison with libmwaw (65 features, with usage counts): [docs/learnings/libmwaw-parity.md](docs/learnings/libmwaw-parity.md).
Plans: [docs/specs/roadmap.md](docs/specs/roadmap.md).

## How we know it works

| Check | Result |
|---|---|
| Same text as libmwaw on the public 346-file corpus | 298 files (details in [reports/differential.md](reports/differential.md)) |
| Pictures found, compared with libmwaw | 143 by both, 0 missed, 22 that only we find ([reports/images.md](reports/images.md)) |
| Spreadsheet/database CSV equal to libmwaw's | 90 of 92 tables ([reports/tables.md](reports/tables.md)) |
| Page size and margins equal to libmwaw's | 341 of 345 |
| A private set of 1,367 real AppleWorks 6 documents (kept off the repo) | text matches libmwaw in 1,366; page 1 matches AppleWorks' own saved thumbnail in 1,226 of 1,364; page count equals the stored count in 1,355 of 1,360 |
| Fuzzing and limits | cargo-fuzz target, mutation tests, every read bounded ([docs/fuzzing.md](docs/fuzzing.md)) |
| Reference renders from AppleWorks itself | in progress: AppleWorks 6 runs in an emulator (Mac OS 9 in QEMU) and prints each document, for page-by-page comparison |

What did not work, and why: [docs/DEAD-ENDS.md](docs/DEAD-ENDS.md). Bugs found in libmwaw and
other libraries: [docs/learnings/upstream-issues.md](docs/learnings/upstream-issues.md).

## How it works

```text
.cwk bytes ─> header ─> zones (text, graphics, tables, pictures) ─> Document model ─┬─> text / JSON / CSV
                                                                                    ├─> layout ─> PDF / HTML / SVG
                                                                                    └─> Markdown
```

The format facts come from published notes, black-box observation of
[libmwaw](https://sourceforge.net/projects/libmwaw/)'s output and debug dumps, and byte
experiments, never from translating its code. Read more:

- [docs/HOW-IT-WORKS.md](docs/HOW-IT-WORKS.md): the pipeline, step by step
- [docs/format/](docs/format/README.md): the file format as we understand it (plus a Kaitai spec)
- [docs/adrs/](docs/adrs/README.md): the decisions and their reasons
- [docs/learnings/](docs/learnings/README.md): research, corpus, visual checks, who needs this

## Development

```sh
make check          # formatters, linters, 200-line file limit, all tests (also the pre-commit hook)
make corpus oracle  # fetch the public sample files and libmwaw's output (not committed)
make differential   # compare with libmwaw: reports/*.md
make fuzz           # cargo-fuzz (nightly); docs/fuzzing.md
make deny           # dependency licences and advisories (cargo-deny)
make web            # static browser viewer into web/dist/
```

Enable the hooks with `git config core.hooksPath .githooks`. Conventions for people and
agents: [AGENTS.md](AGENTS.md). Rust is linted with `clippy` pedantic (warnings are errors,
`unsafe` forbidden), Python with `ruff`, shell with `shellcheck`, Markdown with `pymarkdown`.

Testing on private documents: `tools/survey/survey.py` and `tools/visual/` print totals only;
`tools/privacy/audit.py` checks that no private name or text has reached the repository.

| Path | What |
|---|---|
| `crates/clarisworks` | the parser library |
| `crates/clarisworks-pdf` | layout and the PDF, HTML, SVG and Markdown writers (bundled Liberation fonts) |
| `crates/cwk-cli` | the `cwk` command and `cwk serve` |
| `crates/clarisworks-wasm`, `web/` | WebAssembly bindings and the browser-only viewer |
| `crates/differential` | the comparison with libmwaw over the corpus |
| `tools/` | corpus fetching, visual checks, surveys, privacy audit, research helpers |
| `docs/` | how it works, format notes, ADRs, specs, learnings |

## License

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE),
[ADR 0006](docs/adrs/0006-license-mit-or-apache.md)). [NOTICE](NOTICE) covers the AI authorship,
the clean-room rule, the bundled Liberation fonts (SIL Open Font License 1.1) and what is not
included (sample documents, Apple software). Release archives and `web/dist` also carry the
licences of every Rust crate compiled in (`make licenses` writes the same file).
