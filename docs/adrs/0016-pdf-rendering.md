# 0016. PDF rendering: krilla, bundled Liberation fonts, our own layout model

Status: accepted (2026-12-29)

## Context

Users want to read old ClarisWorks documents without the application. A PDF is the most
portable answer. The user does not want to depend on LibreOffice or any external program, so
the renderer must be pure Rust, build for wasm32, and use permissively licensed crates
(ADR 0006). The parser is still growing (page setup, font names, rulers, frames, tables,
bitmaps are on other branches), so rendering must work with today's model and take the rest
as it lands.

## Options for the PDF writer

| Crate | Unicode text, embedded subset TrueType | Images | Vector paths | wasm32 | License | Maturity |
|---|---|---|---|---|---|---|
| [krilla](https://github.com/LaurenzV/krilla) 0.8.2 | yes: CID fonts, subsetting (`subsetter`), ToUnicode maps, we pass our own glyphs | RGBA, PNG, JPEG | paths, fills, strokes, gradients | yes (pure Rust, no `std::fs` needed) | MIT OR Apache-2.0 | used by Typst for its PDF export; 0.x, frequent releases |
| [pdf-writer](https://github.com/typst/pdf-writer) + [subsetter](https://github.com/typst/subsetter) | yes, but CID font dictionaries, widths, ToUnicode CMaps written by hand | by hand (deflate + XObjects) | by hand (content-stream operators) | yes | MIT OR Apache-2.0 | stable, low level; krilla is built on it |
| [printpdf](https://github.com/fschutt/printpdf) 0.14 | yes (own subsetting) | yes | yes | yes | MIT AND BSD-3-Clause | default `html` feature pulls in the azul layout engine and fontconfig; frequent API rewrites |

## Decision

1. **krilla 0.8.2**, pinned (`=0.8.2`), `default-features = false` plus `raster-images`
   (no `rustybuzz` shaping: we position glyphs ourselves, see below). It gives the PDF
   object plumbing (fonts, subsetting, images, paths) and nothing else; it needs Rust 1.92,
   so `clarisworks-render`, `cwk-cli` and `clarisworks-wasm` declare `rust-version = "1.92"`
   (the parser crate keeps the workspace MSRV). `skrifa` (same version krilla uses, MIT OR
   Apache-2.0) reads cmap, advances and vertical metrics for layout.
2. **Our own layout model** in `clarisworks-render`: `RenderPage { size, items }` with
   `RenderItem::{TextBlock, Image, Shape, Table}` in absolute points, built by
   `build_pages(&Document, Encoding)`. Before it sits a page-free **reading-order layer**
   (`FlowDoc`: paragraph, media and notes blocks plus warnings, in the spirit of pandoc's AST
   and the Old File Viewer's flow document). The PDF writer only draws the model; line
   breaking and pagination are ours (greedy, break after spaces, oversized words split,
   tabs to stops), measured through a `TextMeasure` trait so they are unit-tested with a
   fixed-width fake. One glyph per character, no kerning or ligatures: ClarisWorks itself
   laid text out the same way (QuickDraw advance widths).
3. **Every source of document data enters through one function** in `build/hooks.rs`
   (page geometry, font family, run colour, paragraph format, tokens, body frames, picture
   placement, placed frames, tables, bitmaps, header/footer boxes). Today they return
   defaults (US Letter 612 × 792 pt, 72 pt margins, serif, black, left-aligned); each is
   documented in `docs/specs/pdf-rendering.md` with the model field that will feed it.
4. **Fonts: bundle Liberation Serif, Sans and Mono 2.1.5** (regular, bold, italic, bold
   italic; 12 files, 4.2 MB) inside the crate with `include_bytes!`, unmodified, with the
   licence text in `crates/clarisworks-render/fonts/LICENSE-OFL-1.1.txt`. They are
   metric-compatible with Times, Helvetica/Arial and Courier, so line breaks land close to
   the original. Mac names map by keyword: Times, New York, Palatino, Bookman and unknown
   fonts to serif; Helvetica, Geneva, Chicago, Arial, MS Sans Serif to sans; Courier,
   Monaco to mono. Only the glyphs used are embedded (subsetting), so a one-page letter is
   about 15 KB.
5. **Licence exception, deliberate:** the fonts are under the SIL Open Font License 1.1, not
   MIT/Apache. The OFL explicitly allows bundling the fonts with software under any licence
   and places no conditions on documents made with them; it only requires the fonts to stay
   under the OFL and the licence text to travel with them. Our code stays MIT OR Apache-2.0.
   The fonts are the only non-MIT/Apache files in the repository.
6. **No CJK fallback font.** A Noto CJK subset would add 5–16 MB. Characters the Liberation
   fonts lack (CJK, the Apple logo U+F8FF) are drawn with the font's `.notdef` box glyph, at
   its width. A PDF can map the single `.notdef` glyph to no text, so these characters are
   not searchable or copyable in the output (tested); the model and `cwk text` keep them.
7. **Pictures** are decoded with `oxideav-pict` (`=0.0.8`, ADR 0008) to RGBA and embedded;
   pictures it cannot decode become a grey frame and a warning (`cwk pdf` prints it).

## Consequences

- `cwk pdf` renders all 349 corpus files (1 803 pages, 14 s for the whole corpus in a
  release build); every output opens in poppler (`pdfinfo`), and the 7 pictures
  `oxideav-pict` cannot decode are reported as warnings.
- The WASM module grows from 0.26 MB to 7.5 MB (3.3 MB gzipped) with `renderPdf`; the
  export sits behind the `pdf` cargo feature (default on), so
  `--no-default-features` still builds the 0.26 MB parser-only module.
- Layout fidelity depends on the hooks: until page setup, rulers, font names and frame
  placement are wired, pages are US Letter, left-aligned, serif, and text boxes are not
  placed (they flow as body text only when a document has no body frame).
- Justified text is drawn left-aligned; tab stops other than left align as left.

## Update: narrow fonts (graphics merge)

Liberation Sans Narrow is not bundled: its licence is GPL-2 with a font exception, not
permissive (rule: permissive licences only). Narrow and condensed Mac fonts (Arial Narrow is
an 82 % compressed Arial) instead draw the matching family with a horizontal scale
(`TextStyle.width`, applied as a glyph transform and in measuring). A private AppleWorks 6
document set in Arial Narrow 11 pt wrapped its tab-laid rows and spilled onto a second page;
with the scale its rows stay on their lines.
