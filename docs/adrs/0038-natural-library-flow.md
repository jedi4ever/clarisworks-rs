# 0038. A natural flow for library users: `open`, methods on `Document`, a `Converter`

Status: accepted (2026-12-29)

## Context

After ADR 0037 the library had one root function per format, but a caller still had to know
the pipeline to do anything: read the bytes, call `parse_with(&bytes, &Limits::default())`,
call `detect_encoding`, pass the document and the encoding to `render_pdf_with` with a
`RenderOptions` struct literal. The guide opened with that pipeline. Three loose ends were also
left: the layout's building blocks (`build::`, `layout::`, `fonts::`, `markdown_writer::`, …)
were public and looked like API; JavaScript had no SVG export; and every public error enum and
option struct was exhaustive, so adding a variant or a field (as ADR 0037 did to `RenderError`)
broke callers.

We wrote the examples we wanted first (`docs/library.md` quick start, README) and built the API
to make them compile:

```rust,ignore
use clarisworks_render::prelude::*;
let doc = open("letter.cwk")?;
println!("{}", doc.text());
std::fs::write("letter.pdf", doc.to_pdf()?)?;
let pdf = doc.convert().encoding(Encoding::MacRoman).now(moment).pdf()?;
```

## Decision

1. **Opening is the parser's job.** `clarisworks::open(path)`, `open_bytes(bytes)` and
   `open_with(path, &limits)` parse under `Limits::default()` (or the given caps) and return
   one `clarisworks::Error` (`Io`, `Parse`, `Limit`). `open_with` checks the file size from
   the metadata before reading. Inspection methods on `Document`: `kind()`, `generation()`,
   `encoding()` (the detected one), `text()`, `title()`, `author()`, `has_tables()`,
   `has_pictures()`, `tables()` / `main_table()` (a `Table` enum over spreadsheet and database,
   with `to_csv` and the CLI's `file_name(stem)`).
2. **Conversions are an extension trait in `clarisworks-render`.** `DocumentExt` (sealed,
   implemented for `Document`) adds `to_pdf`, `to_html`, `to_markdown`, `to_svg`,
   `page_count`, `picture_files(stem)` and `convert()`. `Converter` is the small options
   builder (`encoding`, `now`, `html_images`, `render_options`, `markdown_options`, then
   `pdf`, `html`, `markdown`, `markdown_document`, `svg`, `pages`, `page_count`, `warnings`,
   `text`). `clarisworks_render::prelude` re-exports the trait, the builder, `open*`,
   `Document` and `Encoding`; the render crate re-exports the parser as
   `clarisworks_render::clarisworks`, so it is the only dependency a converting program needs.
   `picture_files` (the web viewer's picture tab, moved from the wasm crate) gives each
   picture, the preview, bitmaps and EPS programs as `OutputFile { name, mime, note, bytes }`
   with the CLI's names.
3. **The ADR 0037 functions stay** as the documented low-level layer (`render_*[_with]`,
   `build_pages`, `write_pdf*`, `write_html*`, PNG helpers, `model`, `style`); the high-level
   calls are thin wrappers, so output is byte-identical. Nothing is deprecated: the functions
   are not superseded, they are what the flow is made of. The one deprecated alias
   (`markdown_writer::write_markdown`) is removed with its module path.
4. **Building blocks move behind `#[doc(hidden)] pub mod internals`** (`build`, `fonts`,
   `inline_object`, `layout`, `links`, `markdown_writer`, `metadata`, `pict`, `run_field`),
   declared there with `#[path]` so the files and the crate's own `crate::build::…` paths stay.
   What the CLI and wasm crate needed from them got a supported entry point:
   `Converter::warnings` (was `build::reading_order(..).warnings`), `safe_url`,
   `has_decoder` (was `pict::DECODED_QUICKTIME_CODECS`), `Document::tables` / `main_table`,
   `picture_files`, `DocumentInfo` at the root. The render crate's own tests still use
   `internals::`.
5. **`#[non_exhaustive]`** on `ParseError`, `LimitedParseError`, `clarisworks::Error`,
   `LimitKind`, `RenderError`, `HtmlImages`, `MediaMode`, `Table`, and on the growable structs
   `Document`, `RenderOptions`, `MarkdownOptions`, `MarkdownDocument`, `FrontMatter`,
   `MediaLinks`, `DocumentInfo`, `OutputFile`. Options got builder methods named after their
   fields (`RenderOptions::default().now(t).images(i)`, `MarkdownOptions::default().media(m)`,
   `FrontMatter::new(title).source(name)`, `MediaLinks::new(..)`). Left exhaustive:
   `ConversionTime` (a complete timestamp people write as a literal), `Encoding`, the format's
   own enums (`Generation`, `DocumentKind`, `ObjectKind`) and the layout model structs.
6. **JavaScript:** `ViewerDocument` is documented as the way to use the module (parse once,
   every output); the one-shot functions are conveniences. New `renderSvg(bytes, encoding)` and
   `ViewerDocument.svg(encoding)` (`string[]`, under `Limits::default()`).

## Alternatives

- **A facade crate or a `render` feature on `clarisworks`**, so `clarisworks::open(..)?.to_pdf()`
  works with one crate name. A feature on the parser crate would need the parser to depend on
  the renderer, which depends on the parser: a cycle, unless the parser moved to a third
  crate (`clarisworks-core`) and `clarisworks` became the facade. That renames the crate every
  user depends on and splits the workspace for a naming convenience; the re-export of the
  parser from `clarisworks-render` gives the single dependency without it.
- **A wrapper type** (`clarisworks_render::Document` holding the parsed one). Every model
  field would then be one `.inner` away, and both `Document`s would appear in docs and
  errors. An extension trait keeps one `Document` type.
- **Inherent `to_pdf` on `Document`**: impossible from another crate without the cycle above.
- **A cargo feature `unstable-internals`** instead of a hidden module: the CLI, the wasm crate
  and the render crate's integration tests would all need it enabled, and integration tests
  cannot enable a feature of their own crate. A hidden module named `internals` says the same
  with no build switch.

## Consequences

- Breaking for 0.x callers (CHANGELOG lists every path): the hidden module paths, struct
  literals of the now non-exhaustive option structs, and exhaustive matches of the error
  enums. From now on, adding a variant or an option field is not breaking.
- `docs/library.md` leads with the quick start and tasks; the old pipeline is its last part.
- Each new high-level call has an outside-user integration test (`crates/clarisworks/tests/
  open_test.rs`, `crates/clarisworks-render/tests/convert_test.rs`) and a doc example run
  against `hello.cwk`. CLI and wasm output is unchanged (golden tests).
