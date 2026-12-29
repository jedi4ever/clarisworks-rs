# 0026. Markdown as a reading-order writer

Status: accepted (2026-12-29)

## Context

Users want their old documents as plain, editable text that keeps the structure: headings,
emphasis, lists, footnotes, tables and pictures, for notes apps, wikis, Git and LLM tools.
The PDF and HTML writers (ADR 0016, 0018) reproduce pages; Markdown has no pages, so it must
follow the order a reader meets the text in. The parser already has that order: the zone
graph's reading order behind `cwk text` (ADR 0014: page frames, the body, then the other
frames). The renderer has a reading-order layer (`build::reading_order`, `FlowDoc`), but it
only holds the frames that flow as body text: drawings and AppleWorks 6 column layouts place
their frames instead, so `FlowDoc` alone would lose their text.

## Options

| Option | Text of every frame | Structure (notes, pictures) | Dependencies |
|---|---|---|---|
| Module in `clarisworks-render` on the zone reading order (chosen) | yes, same order as `cwk text` | own paragraph pieces: note anchors and pictures are pieces | none new |
| Writer of `FlowDoc` | no: placed frames are missing | notes are `[n]` text, pictures are pixels | none |
| A new `clarisworks-markdown` crate on `clarisworks` only | yes | yes | none, but repeats picture decoding, run styles, rulers and the table grid, or moves them |
| A Markdown library (`comrak`, `pulldown-cmark` writer) | n/a | needs an AST built by us anyway | new runtime dependency |

## Decision

1. `clarisworks_render::markdown_writer` (folder next to `html_writer/`): `write_markdown(&Document,
   Encoding, &MarkdownOptions) -> MarkdownDocument { text, warnings }` and
   `render_markdown(&Document, Encoding) -> String`. It reuses the renderer's run styles
   (`run_style`), ruler formats (`hooks::paragraph_format`), the header/footer hook, picture
   decoding and the spreadsheet/database grid (`build::main_table_grid`), so hooks wired for
   the PDF (number formats, list labels) show up in Markdown too. The core crate exports the
   reading order it already computes (`text_reading_order`, `body_reading_order`,
   `TextPiece`) and its per-run decoder (`decode_runs`), nothing new is parsed.
2. Order: text zones in the order their first piece appears in the zone reading order;
   footnote frames are left out there and written as GFM definitions at the end; headers and
   footers are left out unless `headers` is set (then headers first, footers after the
   body). Page, column and section breaks write nothing: they are layout, and an HTML
   comment per page would only clutter the text.
3. Each frame is split into paragraphs by the writer itself (`paragraphs.rs`), with the
   same byte rules as the PDF path, into pieces: styled text, line breaks, footnote anchors,
   pictures. The PDF path's paragraphs carry footnote marks as `[n]` text and inline
   pictures as pixels, which Markdown cannot tell apart from document text.
4. Mapping and escaping: `docs/specs/markdown.md`. Emphasis markers follow CommonMark's
   flanking rules (spaces and lone punctuation stay outside markers), every character that
   could start markup is backslash-escaped, block markers are escaped at line starts.
5. Headings come from named styles whose name says heading (any language we have seen), and
   from a conservative guess (short, bold, at least 2 pt larger than the body text; off for
   documents where more than a third of the paragraphs qualify), switchable
   (`guess_headings`, `cwk md --no-heading-guess`).
6. Pictures: `MediaMode::Placeholders` (default; `\[picture N\]`), `Links` (the files
   `cwk images` writes, same names) or `Embed` (`data:` URIs; opt-in, they make files large).
7. Validation: `pulldown-cmark` 0.13 (MIT), pinned, as a dev-dependency only: tests parse
   the output as CommonMark + GFM and check its structure, and that no markup character is
   lost or leaks on the whole public corpus.
8. Entry points: `cwk md`, WASM `renderMarkdown(bytes, encoding)` (feature `pdf`, since the
   writer lives in `clarisworks-render`), and a markdown tab plus `/md` download in `cwk serve`.

## Consequences

- The WASM `renderMarkdown` is only in the build with fonts (feature `pdf`); a fonts-free
  Markdown build would need the shared parts moved out of `clarisworks-render` first.
- Hooks left for other areas, each one function: `lists::ruler_list_label` (list labels
  from rulers), `front_matter::summary_title` (document summary), and `paragraphs::style_name`
  (named styles reached through a parent ruler style). The first two are wired since the
  merge with the parity branch (ruler list labels, document summary).
- Interleaving page-anchored pictures with the text of the page they sit on is not done:
  pictures no token shows come after the text, in file order.
