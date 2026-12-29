# Changelog

## 0.1.0 (unreleased)

- Header: generation byte (ClarisWorks 1 to AppleWorks 6) and document kind.
- Text frames found by scanning `DSET` tags and validated against the chunk descriptors.
- Character runs (font id, face bits, size) for all generations.
- Plain text rendering matching libmwaw's paragraph and page-break handling.
- `cwk info|text|json` CLI and a WebAssembly build (`parseToJson`, `plainText`).
- Corpus fetcher, libmwaw oracle, differential report and libmwaw coverage report.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
