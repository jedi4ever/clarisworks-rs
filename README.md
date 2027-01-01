# clarisworks-rs

Open old **ClarisWorks and AppleWorks** documents (`.cwk`, `.cws`, or no extension) without
AppleWorks, LibreOffice or a Mac: read them as text, JSON, CSV, pictures, PDF, HTML,
Markdown, Word or Excel, from the command line, a browser, or Rust and JavaScript code.

**Try it in your browser:** <https://jedi4ever.github.io/clarisworks-rs/>: drop a file on the
page; it is read right there and never uploaded. Pages can also link to or embed a file
([docs/embedding.md](docs/embedding.md)).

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
| A letter, report or newsletter | PDF or HTML with its fonts, pictures, columns, headers and footers; an editable Word document; plain text; Markdown |
| A drawing or page layout | PDF, one SVG per page, or a Word document with every object in place |
| A spreadsheet or database | CSV with real field names and shown values; an Excel workbook with typed values, formats and formulas; a PDF table |
| Photos and pictures inside documents | every picture as PNG or JPEG at full resolution, including QuickTime-compressed ones |
| A folder of old files | a local web viewer to browse them all, or a batch loop |

## Quick start

Install the latest release (macOS, Linux x86_64 and aarch64) into `~/.local/bin`, checked
against the release's `SHA256SUMS` ([read the script first](scripts/install.sh); other ways and
how the check works: [docs/install.md](docs/install.md)):

```sh
curl -fsSL https://raw.githubusercontent.com/jedi4ever/clarisworks-rs/main/scripts/install.sh | sh
cwk self-update                           # later: replace it with the newest release
```

From the first release on, also with Homebrew or Docker ([docs/install.md](docs/install.md#6-homebrew-after-the-first-release)):

```sh
brew install jedi4ever/tap/cwk           # or: brew install --cask jedi4ever/tap/clarisworks-viewer
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/data" ghcr.io/jedi4ever/clarisworks-rs pdf letter.cwk
```

Or build it (Rust 1.95+):

```sh
cargo build --release -p cwk-cli          # produces target/release/cwk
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
| **CLI** `cwk` | twelve commands, [below](#commands); `cwk help <command>` for options | [docs/cli.md](docs/cli.md) |
| **Local web viewer** `cwk serve` | searchable folder tree; per document: page view, info, text, tables, pictures, PDF, JSON, Markdown; a *download ▾* menu on every tab (PDF, Word, Excel, HTML, Markdown, text, JSON); keyboard shortcuts (`←`/`→`, `1`–`8`, `d`, `/`, `?`) | [docs/viewer.md](docs/viewer.md) |
| **Browser only, no server** | [jedi4ever.github.io/clarisworks-rs](https://jedi4ever.github.io/clarisworks-rs/) (or `make web` → `web/dist/`); drop files on the page; everything runs in the tab, nothing is uploaded; the same *download ▾* menu (PDF, Word, Excel, HTML, Markdown, text, JSON); `?src=` links and an embeddable `<clarisworks-viewer>` | [docs/web-viewer.md](docs/web-viewer.md), [docs/embedding.md](docs/embedding.md) |
| **Desktop app** (macOS, Linux, Windows) | the browser viewer in a Tauri window: double-click `.cwk` files, File > Open, Save As through the native panel; `make desktop` | [docs/desktop.md](docs/desktop.md) |
| **Rust library** | `clarisworks-render` (`open`, then `to_pdf` / `to_html` / `to_markdown` / `to_svg`; re-exports the parser) or `clarisworks` alone (text, tables, model) as git dependencies | [docs/library.md](docs/library.md) |
| **WebAssembly / JavaScript** | `make web` (ES module) or `make wasm-smoke` (Node); `parseToJson`, `plainText`, `ViewerDocument` (parse once, every output), one-shot `parseToJson`, `plainText`, `renderPdf`, `renderHtml`, `renderMarkdown`, `renderSvg` | [docs/javascript.md](docs/javascript.md) |

### Commands

| Command | What it does | Typical example |
|---|---|---|
| `info` | kind, version, page, fonts, pictures | `cwk info letter.cwk` |
| `text` | plain text in reading order | `cwk text letter.cwk > letter.txt` |
| `json` | the parsed document model | `cwk json letter.cwk \| jq .header` |
| `pdf` | the pages as PDF (bundled fonts, no external programs) | `cwk pdf --out pdf/letter.pdf letter.cwk` |
| `html` | the pages as one self-contained HTML file, no scripts | `cwk html letter.cwk` |
| `md` | Markdown (CommonMark + GFM) with its pictures | `cwk md --out export/ letter.cwk` |
| `svg` | one SVG per page | `cwk svg --out pages drawing.cwk` |
| `docx` | a Word document ([docs/office-export.md](docs/office-export.md)) | `cwk docx letter.cwk` |
| `xlsx` | spreadsheets and databases as an Excel workbook | `cwk xlsx budget.cws` |
| `images` | every picture, painting and EPS at full resolution | `cwk images --out pictures letter.cwk` |
| `table` | a spreadsheet or database as CSV | `cwk table budget.cws > budget.csv` |
| `serve` | browse a folder in a browser (binds `127.0.0.1`; no login) | `cwk serve --root old-docs` |
| `version` | version, git commit, build date, target, features (`--json`) | `cwk version` |
| `self-update` | replace `cwk` with the latest release, checksum-verified (`--check` only reports) | `cwk self-update` |

`cwk help <command>` (or `cwk <command> --help`) lists a command's options, defaults, output
file names and examples; [docs/cli.md](docs/cli.md) has all of them. Text encodings (Mac Roman,
Windows-1252, Shift-JIS) are detected or forced with `--encoding`; `CWK_NOW` fixes the date
fields in PDF and HTML. Exit codes: 0 success, 1 the conversion failed, 2 a usage error.

### Library and WebAssembly

```rust
use clarisworks_render::prelude::*;

let doc = open("letter.cwk")?; // any file: safety limits on by default
println!("{:?}, {} page(s)\n{}", doc.kind(), doc.page_count()?, doc.text());
std::fs::write("letter.pdf", doc.to_pdf()?)?; // also to_html, to_markdown, to_svg
let pdf = doc.convert().encoding(Encoding::Windows1252).pdf()?; // options only when needed
```

[docs/library.md](docs/library.md) is the Rust guide: quick start, then tasks (inspect, text,
tables as CSV, pictures as files, PDF, HTML, Markdown, SVG), options, limits and safety,
errors, and the low-level layer (the document model, laid-out pages, drawing objects), all
compiled by the tests. [docs/javascript.md](docs/javascript.md) covers
the WebAssembly module: building, loading in a browser, worker or Node, every export. Both are
0.x: the API may change. `cargo doc --no-deps --open` has every public item documented.

### Other platforms

- **Ready-made binaries**: each `v*` tag publishes a GitHub Release with a macOS universal
  (Apple Silicon + Intel, macOS 11+) and static Linux x86_64 and aarch64 archives plus
  `SHA256SUMS` ([docs/building.md](docs/building.md#ci-githubworkflowsreleaseyml));
  `scripts/install.sh` and `cwk self-update` install them ([docs/install.md](docs/install.md)).
- **Homebrew** (macOS, Linuxbrew): `brew install jedi4ever/tap/cwk`, the desktop app with
  `brew install --cask jedi4ever/tap/clarisworks-viewer`; the tap is updated by each final
  release from the first tag on ([ADR 0058](docs/adrs/0058-docker-image-and-homebrew-tap.md)).
- **Docker** (`linux/amd64`, `linux/arm64`): `ghcr.io/jedi4ever/clarisworks-rs`, the static
  `cwk` on distroless as a non-root user, also for `cwk serve`
  ([docs/install.md](docs/install.md#7-docker-after-the-first-release)); `docker build -t cwk .`
  builds it from source.
- **Desktop app**: installers for macOS (universal `.dmg`), Linux (`.deb`, AppImage) and
  Windows (`.msi`, setup `.exe`) are built with each release from the next tag on; unsigned
  for now, so macOS needs right-click > Open once ([docs/desktop.md](docs/desktop.md)).
- **Static Linux binaries**: `make dist-linux` (musl, x86_64 and aarch64, into `target/dist/`).
- **macOS universal binary** from Linux: `make macos` (needs Zig + cargo-zigbuild). On a Mac:
  install rustup and `xcode-select --install`, then `cargo build --release -p cwk-cli`. An
  ad-hoc signed binary needs `xattr -d com.apple.quarantine cwk` once. See [docs/building.md](docs/building.md).

## Status

<!-- capabilities:start -->
64 of 64 capabilities done (✅ done, 🟡 partial; the same list as the [timelapse](docs/HISTORY.md), from [docs/history/capabilities.toml](docs/history/capabilities.toml)).

| Read the file | Pictures | Layout & print | Outputs & apps | Proof |
|---|---|---|---|---|
| ✅ Header & kind | ✅ PICT pictures | ✅ Shapes & lines | ✅ Command line | ✅ libmwaw diff |
| ✅ Text frames & runs | ✅ Saved preview | ✅ Groups & frames | ✅ WebAssembly | ✅ Fuzzing, limits |
| ✅ Footnotes, fields | ✅ Painting bitmaps | ✅ Gradients, patterns | ✅ Tables as CSV | ✅ Thumbnail check |
| ✅ Fonts & encodings | ✅ Embedded EPS | ✅ Rotation | ✅ PDF | ✅ libmwaw parity |
| ✅ Rulers & styles | ✅ QuickTime pictures | ✅ Columns & wrap | ✅ HTML | ✅ Privacy audit |
| ✅ Character styles | ✅ Picture placement | ✅ Page fields | ✅ cwk serve viewer | ✅ CLI help |
| ✅ Cell formats | ✅ PDF pictures | ✅ Print-record paper | ✅ Mac, Linux, Win | ✅ Release CI |
| ✅ Links, bookmarks | ✅ Turned & mirrored | ✅ Sheet print setup | ✅ SVG | ✅ SDK docs |
| ✅ Mac font metrics | ✅ Text in pictures | ✅ Drawing page grid | ✅ Markdown | ✅ AppleWorks oracle |
| ✅ Line spacing | ✅ Wrap around shapes | ✅ Database layouts | ✅ Static web viewer | ✅ MIT licence |
| ✅ Presentations | ✅ Clip-art libraries | ✅ Sheets in drawings | ✅ Desktop app | ✅ Browser tests |
| ✅ Database fonts | ✅ Charts | ✅ Text wrap | ✅ Install & packages | ✅ Code coverage |
| ✅ Creator & PRONOM |  | ✅ Underlined lines | ✅ Word & Excel export | ✅ Releases to 1.3.0 |
<!-- capabilities:end -->

Not yet: pictograms print as plain bars.
Feature-by-feature comparison with libmwaw (65 features, with usage counts): [docs/learnings/libmwaw-parity.md](docs/learnings/libmwaw-parity.md).
Plans: [docs/specs/roadmap.md](docs/specs/roadmap.md).

## How we know it works

![AppleWorks 6 in an emulated Mac OS 9 opens a public sample document and prints it; the last frames show AppleWorks' printed page next to ours](docs/media/emulator-demo.gif)

*The reference: real AppleWorks 6 in an emulated Mac OS 9 opens a sample document and prints
it; the last frames put its printed page next to ours ([MP4](docs/media/emulator-demo.mp4),
[how](docs/learnings/emulator.md)).*

| Check | Result |
|---|---|
| Same text as libmwaw on the public 362-file corpus | 321 files; 357 counting the 36 spreadsheets and databases where libmwaw is wrong, checked against AppleWorks's prints ([reports/differential.md](reports/differential.md), [table-parity.md](docs/learnings/table-parity.md)) |
| Pictures found, compared with libmwaw | 152 by both, 0 missed, 26 that only we find ([reports/images.md](reports/images.md)) |
| Spreadsheet/database CSV equal to libmwaw's | 98 of 100 tables; the other 2 differ where libmwaw is wrong ([reports/tables.md](reports/tables.md)) |
| Page size and margins equal to libmwaw's | 352 of 356 |
| A private set of 1,367 real AppleWorks 6 documents (kept off the repo) | text matches libmwaw in 1,366; page 1 matches AppleWorks' own saved thumbnail in 1,226 of 1,364; page count equals the stored count in 1,355 of 1,360 |
| Code coverage of the test suite | lines: clarisworks 99.0 %, clarisworks-render 98.9 %, cwk-cli 94.6 % (`make code-coverage`, gated against [a baseline](reports/code-coverage-baseline.txt); [docs/testing.md](docs/testing.md#code-coverage)) |
| Scored against AppleWorks's own print (layout difference, 0 = identical; words in place) | word processing 0.039, 98.2 %; spreadsheets 0.047, 99.7 %; databases 0.035, 99.6 %; drawings 0.045, 98.6 %; 800 private documents 0.052, 98.9 %, 95.0 % of their lines within half a point ([docs/HISTORY.md](docs/HISTORY.md#where-it-stands), [print-comparison.md](docs/learnings/print-comparison.md)) |
| Fuzzing and limits | cargo-fuzz target, mutation tests, every read bounded ([docs/fuzzing.md](docs/fuzzing.md)) |
| Reference renders from AppleWorks itself | AppleWorks 6 in an emulator (Mac OS 9 in QEMU) printed 341 of 349 public files (1,973 pages) and 800 private documents; page counts equal ours for all 341 public ones and 799 of 800 private ones ([tools/emulator](tools/emulator/README.md), [docs/learnings/emulator.md](docs/learnings/emulator.md), ADR 0031) |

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
- [docs/HISTORY.md](docs/HISTORY.md): how it got good, told through the measurements (libmwaw, thumbnails, AppleWorks itself), with a timelapse of the feature checklist turning green
- [docs/format/](docs/format/README.md): the file format as we understand it (plus a Kaitai spec)
- [docs/adrs/](docs/adrs/README.md): the decisions and their reasons
- [docs/learnings/](docs/learnings/README.md): research, corpus, visual checks, who needs this
- [docs/learnings/other-parsers.md](docs/learnings/other-parsers.md): every other ClarisWorks reader we found, what each may be used for under its licence, and where one does something we don't

## Development

```sh
make check          # formatters, linters, 200-line file limit, all tests (also the pre-commit hook)
make corpus oracle  # fetch the public sample files and libmwaw's output (not committed)
make differential   # compare with libmwaw: reports/*.md
make fuzz           # cargo-fuzz (nightly); docs/fuzzing.md
make deny           # dependency licences and advisories (cargo-deny)
make web            # static browser viewer into web/dist/
make e2e            # browser end-to-end tests in headless Chrome (CHROME, CHROMEDRIVER)
```

Enable the hooks with `git config core.hooksPath .githooks`. Conventions for people and
agents: [AGENTS.md](AGENTS.md). The test layers and how to run them: [docs/testing.md](docs/testing.md). Rust is linted with `clippy` pedantic (warnings are errors,
`unsafe` forbidden), Python with `ruff`, shell with `shellcheck`, Markdown with `pymarkdown`.

Testing on private documents: `tools/survey/survey.py` and `tools/visual/` print totals only;
`tools/privacy/audit.py` checks that no private name or text has reached the repository.

| Path | What |
|---|---|
| `crates/clarisworks` | the parser library |
| `crates/clarisworks-render` | layout and the PDF, HTML, SVG and Markdown writers (bundled Liberation fonts) |
| `crates/clarisworks-office` | the Word (DOCX) and Excel (XLSX) writers |
| `crates/cwk-cli` | the `cwk` command and `cwk serve` |
| `crates/clarisworks-wasm`, `web/` | WebAssembly bindings and the browser-only viewer |
| `crates/differential` | the comparison with libmwaw over the corpus |
| `crates/e2e` | browser end-to-end tests (WebDriver, headless Chrome; [docs/testing.md](docs/testing.md)) |
| `tools/` | corpus fetching, visual checks, surveys, privacy audit, research helpers |
| `docs/` | how it works, format notes, ADRs, specs, learnings |

## License

MIT ([LICENSE](LICENSE), [ADR 0048](docs/adrs/0048-mit-licence-only.md)). [NOTICE](NOTICE) covers the AI authorship,
the clean-room rule, the bundled Liberation fonts (SIL Open Font License 1.1) and what is not
included (sample documents, Apple software). Release archives and `web/dist` also carry the
licences of every Rust crate compiled in (`make licenses` writes the same file).
