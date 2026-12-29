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
- Resource limits for untrusted input: `Limits`, `parse_with`, `probe` (ADR 0017).
- Kaitai Struct spec `docs/format/clarisworks.ksy` (header, `ETBL`, `SNAP`, text `DSET`),
  checked against the corpus by `make ksy-check`; `deny.toml` + `make deny`; `make msrv`
  (`rust-version` corrected to 1.95).
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
