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
- Graphics zones (`Document.graphics`): every object's bounds, kind (rectangle, rounded
  rectangle, oval, line, arc, polygon/Bézier, text frame, group, picture, other zone frames),
  z-order, rotation and style (line width/colour, fill colour/pattern/gradient/wallpaper).
- Zone graph and libmwaw's reading order: `plain_text` now includes text boxes, headers,
  footers, inline groups and footnotes; differential 159 → 249 of 346 files.
- `Document::layout()`: pages with placed objects in page coordinates; `Document.page_setup`.
- `cwk svg`: one SVG per page.
- Text zones: tokens and sections (`TextFrame.flow`); frames whose run block does not decode
  keep their text.
- Linting for every language: clippy pedantic, ruff, shellcheck, pymarkdown; all in `make check`
  and the pre-commit hook.
