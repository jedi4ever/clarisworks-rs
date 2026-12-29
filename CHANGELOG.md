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
- Styles and page setup (ADR 0013): `Document.page` (size, margins, header/footer zones, page
  counts, print record), `Document.fonts` with `font_name` and `font_encoding_hint` for every
  generation, `CharRun.color`, `TextFrame.paragraphs` with resolved `ruler_id`,
  `Document.rulers` (alignment, indents, line spacing, space before/after, tabs) and named
  styles (`Document.styles`). `cwk info` prints page, fonts, ruler and style counts.
  `make page-oracle` + `reports/pages.md` compare page setups with libmwaw.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
