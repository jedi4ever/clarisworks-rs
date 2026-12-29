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
- Text tokens (`TextFrame.tokens`): footnotes, inline graphics, page-number/page-count fields
  and mail-merge fields with their names; `Document.zones` summarises non-text zones and the
  objects of graphics groups. `plain_text` prints footnote markers and text, `«field»` names
  and the text boxes of inline graphics as libmwaw does (ADR 0009). All word-processing files
  now match or are contained in libmwaw's text; 165 matches overall (was 159).
- Text frames whose character runs do not validate are kept without runs (23 zones in 14
  corpus files were lost).
- Encoding detection (`Document::detect_encoding`, `EncodingChoice`): Shift-JIS,
  Windows-1252 or Mac Roman from the text bytes; `cwk text --encoding auto` is the default and
  the WASM `plainText` accepts `auto` (ADR 0010). `reports/encodings.md`.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
