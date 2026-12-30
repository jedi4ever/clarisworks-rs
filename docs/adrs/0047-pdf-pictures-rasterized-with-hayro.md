# 0047. QuickTime 'PDF ' pictures drawn as pixels with hayro outside the PDF

Status: accepted (2026-12-30)

## Context

AppleWorks 6 on Mac OS X stores a pasted PDF graphic as a `QTIM 'PDF '` record: a whole PDF
document. Since ADR 0030 the PDF writer embeds its page 1 as a vector form XObject, but every
other output showed a 1x1 light grey stand-in stretched over the frame. The web viewer's
Document tab is the HTML writer's output, so a user saw a word-processing document whose only
content is such a picture as a blank grey box. Counts: 2 of 1,368 private AppleWorks 6
documents (one page each; one a `/Rotate 270` page holding a single DCT JPEG, one a large
vector page of 2834 x 2301 points); none in the public corpus.

ADR 0030 rejected a rasterizer as too large. `hayro` (by krilla's author)
has since become a complete pure-Rust PDF renderer: `hayro` 0.10.0, `MIT OR Apache-2.0`,
`#![forbid(unsafe_code)]`, CPU only (`vello_cpu`), builds for `wasm32-unknown-unknown`.

## Decision

1. **Page 1 is drawn with hayro** (`pict::rasterize_pdf`) for HTML (both image modes), the
   Markdown writer's embedded media, the SVG writer, `picture_png` and so `cwk images --format
   png`, the wasm viewer and `renderHtml` / `renderSvg`. `/Rotate` and the crop box are
   honoured (hayro's `render_dimensions` / `initial_transform`); pixels are unpremultiplied
   RGBA, transparent where the page paints nothing, as the vector form is in the PDF.
2. **Resolution.** `PdfResolution::Frame` (the viewer's `HtmlImages::FitToFrame`): two pixels
   per frame point on each axis, the rule of `image_scale`. `PdfResolution::Full` (`cwk html`,
   downloads, Markdown, SVG, PNG files): 300 dpi of the page, or finer when the page's largest
   image would otherwise lose pixels (its longer pixel side over the page's longer side).
3. **Bounds on hostile input.** Only page 1 is drawn; at most 40 Mpx (`MAX_PDF_PIXELS`, a
   160 MB buffer) and 16,384 pixels a side, at least 1. A document hayro refuses gives `None`
   and the writer keeps the grey stand-in; the call is wrapped in `catch_unwind` too (hayro
   returns errors for what it cannot read, but a panic in a dependency would otherwise end a
   whole conversion; on wasm, which aborts on panic, only the error path applies). Truncated and bit-flipped documents
   are tested.
4. **Rasterizing is lazy.** `decode_picture` still returns the stand-in with `RgbaImage.pdf`;
   the HTML writer and `picture_png` draw the page when they need pixels, so `cwk pdf` costs
   nothing more and the PDF writer's vector path is unchanged.
5. **Files keep the stored PDF.** `cwk images` (new default `ImageFormat::Auto`) and the
   viewers' picture downloads (`picture_files`, `cwk serve`) still write the payload as
   `.pdf`; only an explicit `--format png` writes the drawn page. `cwk md`'s linked media use
   PNG so that Markdown viewers show them.
6. **Features.** `default-features = false, features = ["embed-fonts"]`: PDFium's Foxit
   stand-ins for the standard 14 fonts (BSD-3-Clause, 300 KB, in NOTICE; their licence file
   lives in the crate's `assets/`, which `tools/licenses/third_party.py` now also reads). The
   Adobe CJK CMaps (`embed-cmaps`, 250 KB) are left out.

## Consequences

- Private files (tatoine; our HTML picture vs `pdftoppm -cropbox -r 150` of the extracted
  payload, both on white, poppler's image resized to ours; mean absolute difference per
  channel, 0–1):

  | File | Page | Mode | Our pixels | Aspect ours / poppler | Mean difference |
  |---|---|---|---|---|---|
  | 1337 | 728.4 x 515.76 pt, `/Rotate 270`, one 3035 x 2149 JPEG | Original | 2149 x 3035 | 0.7081 / 0.7082 | 0.0052 |
  | 1337 | | FitToFrame (481 x 680 pt frame) | 962 x 1359 | 0.7079 / 0.7082 | 0.0080 |
  | 0998 | 2834 x 2301 pt, vector only | Original (40 Mpx cap) | 7011 x 5693 | 1.2315 / 1.2317 | 0.0245 |
  | 0998 | | FitToFrame (592 x 481 pt frame) | 1184 x 962 | 1.2308 / 1.2317 | 0.0339 |

  On 0998, 2.6 % of pixels differ by more than 32/255 and none by more than 128/255
  (anti-aliasing of thin lines). `cwk images --format png` gives the Original numbers. `cwk
  html` takes 0.6–0.8 s on these files (`cwk pdf` 0.01 s).
- Size: the release `cwk` grows from 13.2 MB to 22.0 MB, the `wasm-web` module from 9.6 MB to
  13.9 MB (gzip 3.9 → 5.3 MB), before wasm-bindgen/wasm-opt. krilla 0.8.2 pins
  `hayro-syntax` 0.7 and `skrifa` 0.42 while hayro 0.10 uses 0.10 and 0.50, so both versions
  are compiled (`make deny` warns on duplicates only). A krilla release on the same hayro
  would shrink this; an older hayro (0.7, which shares krilla's versions) would pull `image`
  and an older `vello_cpu` instead.
- Only page 1 is drawn (as in the PDF); CJK text in an unembedded font that needs a predefined
  CMap draws nothing in the pixel outputs.
