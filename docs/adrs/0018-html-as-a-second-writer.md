# 0018. HTML as a second writer of the layout model

Status: accepted (2026-12-29)

## Context

Users want to look at a document as a page in the browser, not only as text, pictures or an
embedded PDF viewer (which some browsers and sandboxed frames do not show). `cwk serve`
shows documents in a browser tab, and the WebAssembly build should be able to show a page
without a PDF viewer. The PDF renderer (ADR 0016) already turns a `Document` into
`RenderPage`s of absolutely placed text segments, images, shapes and tables; the PDF writer
only draws them. The input documents are untrusted.

## Options

| Option | Same layout as the PDF | Real text | Size | Notes |
|---|---|---|---|---|
| Second writer of `RenderPage` (chosen) | yes, by construction | yes | small; pictures as PNG | positions in CSS points; browser fonts |
| Flowing HTML from the reading-order layer (`FlowDoc`) | no: the browser breaks lines | yes | smallest | reflows; loses frames, page breaks, positions |
| PDF pages rasterised to PNG | yes | no (not searchable) | large | needs a PDF rasteriser |
| SVG `<text>` per page | yes, `textLength` can force widths | partly (copy joins lines) | small | selection and copy behave worse than HTML |

## Decision

1. `clarisworks_render::write_html(&[RenderPage]) -> String` (and `write_html_titled`) in
   `html_writer/`, beside `pdf_writer/`: one self-contained HTML document, each page a
   fixed-size white box in CSS points. `render_html(&Document, Encoding)` lays out and writes
   in one call. The writer reads only the layout model, so every hook wired for the PDF
   shows up in HTML too. `cwk html`, WASM `renderHtml` and the document tab of `cwk serve`
   call it.
2. Text segments are absolutely placed `<span>`s with real text. CSS cannot place text by
   its baseline, so each span has `line-height: 0` and an empty `::after` inline block `1em`
   tall: the line box then starts exactly one font size above the baseline, and
   `top = baseline - size` is exact for any font the browser picks.
3. Fonts: the family's CSS stack starts with the Liberation face the PDF uses, then the
   metric-compatible Times New Roman / Arial / Courier New, then the generic family. Fonts
   are not embedded (4.2 MB; no subsetter for web fonts in the tree).
4. Pictures are PNG `data:` URIs encoded with the `png` crate (MIT OR Apache-2.0), already in
   the dependency tree through krilla and `cwk-cli`, pinned `=0.18.1`. Base64 is a 20-line
   function of ours. Shapes and table grids are inline SVG, consecutive shapes in one
   overlay.
5. Safe by default: all text and the title are escaped (`& < > " '`; control characters
   dropped), numbers are formatted by us (finite, clamped), there is no script, no external
   URL, one inline `<style>`, and a `<meta http-equiv="Content-Security-Policy">` with
   `default-src 'none'; img-src data:; style-src 'unsafe-inline'`
   (`HTML_CONTENT_SECURITY_POLICY`, for servers to send as a header too).

## Consequences

- PDF and HTML pages look the same (checked side by side on 12 corpus files); text the PDF
  draws as `.notdef` boxes (CJK) is real text in HTML, but its lines were broken with the
  box widths, so they can run wider than in the original.
- Browsers without the Liberation or metric-compatible fonts show slightly different widths;
  positions of line starts stay exact.
- Copying text gives one line per segment (absolutely placed spans copy as blocks).
- The model has no original Mac font name, so the font stack cannot start with it; adding
  one to `TextStyle` is a model change for the font-name hook's owner.

## Addendum: picture resolution

Shrinking pictures is a display optimisation, never a conversion choice: `cwk html`, the WASM
`renderHtml` and the viewer's HTML download keep every stored pixel (JPEG bytes as stored,
other pictures as full-size PNG). Only the viewer's on-screen document tab asks for
`HtmlImages::FitToFrame` (at most 2 pixels per frame point), which made a 72 MB photo
document's page 3 MB instead of 62 MB. The PDF writer and `cwk images` never shrink.


## Addendum: parity with the PDF

ADR 0049 makes the PDF the reference drawing and measures HTML against it: segments carry a
`letter-spacing` that spreads the glyphs to their laid-out width (no kerning or ligatures),
Reduce or Enlarge scales the page onto its sheet, and lines under one CSS pixel are drawn one
pixel wide.
