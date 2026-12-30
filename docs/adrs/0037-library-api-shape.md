# 0037. Library API shape: one root call per format, PNG and SVG in the render crate

Status: accepted (2026-12-29)

## Context

Writing the SDK guide (ADR 0036) showed four rough spots in the public API of
`clarisworks-render` and `clarisworks`:

1. PDF and HTML were called at the crate root (`render_pdf`, `render_html`), Markdown only
   through `markdown_writer::{render_markdown, write_markdown}`, with a different name for
   the options form.
2. The crate says it writes SVG, but the per-page SVG writer lived in the CLI (`cwk svg`), so
   library users could not get it.
3. `decode_picture` gave RGBA pixels only; the CLI and the wasm viewer each had their own
   copy of the same PNG encoder, and library users needed a third.
4. `GraphicStyle::from_bytes` was public, but its parameter type `StyleBytes` sat in a
   private module, so nobody outside the crate could call it.

## Decision

1. **One call per format at the crate root**, each with a `_with` form when it has options:
   `render_pdf[_with]`, `render_html[_with]`, `render_markdown[_with]` (`MarkdownOptions`,
   returning `MarkdownDocument` with warnings), `render_svg`. Option and result types are
   re-exported next to them (`MarkdownOptions`, `MarkdownDocument`, `FrontMatter`,
   `MediaMode`, `MediaLinks`, `DocumentInfo`, `RgbaImage`, `decode_picture`). Module paths keep
   working; `markdown_writer::write_markdown` stays as a deprecated alias of
   `render_markdown_with`.
2. **`render_svg(doc, encoding) -> Vec<String>`**, one SVG document per page of
   `Document::layout()` (page `n` at index `n - 1`), moved from the CLI unchanged into
   `clarisworks-render` (`svg_writer/`); `cwk svg` only names and writes the files. It cannot
   fail (an undecodable picture is a placeholder), so it returns no `Result`, like
   `render_markdown`. Its base64 is the HTML writer's (same RFC 4648 output).
3. **PNG helpers in `clarisworks-render`**, the crate that already depends on `png`:
   `encode_png(&RgbaImage)`, `picture_png(&Picture)` (decode, then encode) and
   `bitmap_png(&Bitmap)`, all 8-bit RGBA, returning `RenderError::{UndecodablePicture, Png}`.
   `cwk images`, `cwk svg` and the wasm viewer's picture downloads use them, so there is one
   PNG path for files; the CLI and wasm crates no longer depend on `png` themselves. The
   parser crate gets no new dependency. The HTML writer keeps its own `data:` URI encoding
   (RGB when every pixel is opaque) so HTML output does not change.
4. **Prefer the smaller surface**: `StyleBytes` and `GraphicStyle::from_bytes` are
   `pub(crate)` (decoding raw record bytes is the parser's job; users get `GraphicStyle` from
   the document). The same check (`-W unnameable_types`) found `start_link`, `end_link` and
   `OpenLink` in `markdown_writer::links`, public functions taking the private `Line`: now
   `pub(crate)`. The wasm crate's `ViewerDocument` and `ViewerFile` were exported to
   JavaScript but unnameable from Rust; they are re-exported at its root (JS unchanged).

Output stays byte-identical: `crates/cwk-cli/tests/golden_output_test.rs` compares `cwk svg`
and `cwk images` with files the CLI wrote before the move, and a run over the public corpus
(349 files: `cwk svg`, `cwk images`, `cwk images --format pict`; 3,898 output files and
stdout logs) gave the same SHA-256 for every file.

## Consequences

- `RenderError` has two more variants; code that matched it exhaustively must add them (the
  crates are 0.x, CHANGELOG lists it).
- Deeper paths that are still public for the CLI and tests (`build::*`, `layout::*`,
  `markdown_writer::outline`, `links::safe_url`, `pict::DECODED_QUICKTIME_CODECS`) are left
  as they are: they are building blocks, not entry points, and narrowing them is a separate
  change.
- Both points were settled by ADR 0038: the building blocks moved behind a hidden
  `internals` module and the error enums are `#[non_exhaustive]`.

## Addendum: SVG pages

Since ADR 0049, `render_svg` writes the laid-out pages (`build_pages`) instead of
`Document::layout()`, with `render_svg_with` (render options) and `write_svg` (pages) beside it;
it still returns no `Result` (empty only if the bundled fonts fail to parse).
