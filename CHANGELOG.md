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
- Spreadsheets and databases (`Document.spreadsheets`, `Document.databases`): cell table
  walk, integer / 80-bit / text / formula cells with saved results, formulas decoded to
  `=A1+B2` text, database field directory (names, kinds, formulas, choices) and records.
  `cwk table` prints CSV or writes one file per table (`--out`); table documents' plain text is
  their tab-separated grid. Differential compares with `mwaw2csv` (`reports/tables.md`): 90 of
  92 tables match; text matches rise from 159 to 196 files.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
