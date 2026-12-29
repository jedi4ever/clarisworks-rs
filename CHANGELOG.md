# Changelog

## 0.1.0 (unreleased)

- Header: generation byte (ClarisWorks 1 to AppleWorks 6) and document kind.
- Text frames found by scanning `DSET` tags and validated against the chunk descriptors.
- Character runs (font id, face bits, size) for all generations.
- Plain text rendering matching libmwaw's paragraph and page-break handling.
- `cwk info|text|json` CLI and a WebAssembly build (`parseToJson`, `plainText`).
- Corpus fetcher, libmwaw oracle, differential report and libmwaw coverage report.
- Pictures: embedded PICT and the saved preview (`Document.pictures`); `cwk images` writes
  PNG (via `oxideav-pict`) or the original `.pct`; `cwk info` lists pictures; the differential
  compares pictures with libmwaw's (`reports/images.md`).
- PDF rendering in pure Rust (`clarisworks-pdf`, ADR 0016): reading-order layer, line
  breaking, pagination, headers/footers, embedded pictures, bundled Liberation fonts (OFL 1.1)
  subset into the PDF; `cwk pdf [--out FILE] [--encoding ...]`, WASM `renderPdf(bytes,
  encoding)` (cargo feature `pdf`), `make pdf-smoke`. Page setup, font names, rulers, frames,
  tables and bitmaps plug in through `build/hooks.rs`.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
