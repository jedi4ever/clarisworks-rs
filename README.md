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

## Status (v0.1, first slice)

| Area | State |
|---|---|
| Header: generation (CW1–AW6) and document kind | done |
| Text frames: body, headers, footers, footnotes, text boxes | done |
| Character runs (font id, face, size) | done |
| Encodings: Mac Roman, Windows-1252, Shift-JIS (chosen by caller) | done |
| Pictures: embedded PICT and the saved preview, exported as PNG or PICT | done |
| Footnote / field tokens, paragraph rulers, font names | next (see roadmap) |
| Graphics zones: shapes, polygons, pictures, styles, frames; page placement; reading order | done |
| Drawings and page layouts as SVG (`cwk svg`) | done (text wrapping estimated) |
| Spreadsheets, databases, charts, painting bitmaps | planned |

Differential result on the corpus: **249 of 346 files have the same text as libmwaw**: 153 of
154 word-processing files and 95 of 99 drawings, text boxes, headers and footers in libmwaw's
order. See
[reports/differential.md](reports/differential.md).

## Quick start

```sh
cargo build --release -p cwk-cli
./target/release/cwk info letter.cwk
./target/release/cwk text --encoding mac-roman letter.cwk
./target/release/cwk json letter.cwk
./target/release/cwk images --out pictures letter.cwk     # PNG; --format pict keeps the originals
./target/release/cwk svg --out pages letter.cwk           # one SVG per page
```

`cwk svg` writes `<name>-page-<n>.svg`: shapes with their line and fill colours, polygons and
curves, text frames with their text, embedded pictures as PNG.

`cwk images` writes `<name>-picture-<n>.png` for every embedded picture and
`<name>-preview.png` for the thumbnail the application saved (skip it with `--no-preview`).
Pictures the PNG decoder cannot handle are written as `.pct` instead, and the output says so.
On the corpus: 182 pictures, 175 as PNG, and every picture libmwaw extracts is found
(see [reports/images.md](reports/images.md)).

To extract every picture from a folder of old documents:

```sh
for f in old-docs/*; do cwk images --out pictures "$f"; done
```

Library:

```rust
let bytes = std::fs::read("letter.cwk")?;
let doc = clarisworks::parse(&bytes)?;
println!("{:?} {}", doc.header.kind, doc.plain_text(clarisworks::Encoding::MacRoman));
```

WebAssembly: `make wasm`, then `wasm-bindgen --target web` on
`target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm`. Exports `parseToJson(bytes)` and
`plainText(bytes, encoding)`.

## Development

```sh
make check          # all formatters, linters, the 200-line limit and every test (see Linting)
make corpus oracle  # fetch the sample files and libmwaw's text for them (not committed)
make differential   # compare text and pictures with libmwaw: reports/differential.md, images.md
make coverage       # needs scripts/build-libmwaw-debug.sh; writes reports/coverage.md
```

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
| `crates/clarisworks-wasm` | WebAssembly bindings |
| `crates/differential` | `cwk-differential`: compares with libmwaw over the corpus |
| `tools/corpus` | fetches the public sample files and libmwaw's text for them |
| `tools/coverage` | reads libmwaw debug dumps into `reports/coverage.md` |
| `tools/research` | one-off helpers used while working out the format |
| `docs/` | how it works, dead ends, format notes, ADRs, specs, learnings |

## License

MIT OR Apache-2.0, at your option (see [ADR 0006](docs/adrs/0006-license-mit-or-apache.md)).
