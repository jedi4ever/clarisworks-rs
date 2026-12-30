# 0030. Patterns, rotation, PDF pictures, cell wrap and extra faces in the renderer

Status: accepted (2026-12-29)

## Context

After the graphics and pagination work the renderer still drew several stored styles
approximately (`docs/learnings/libmwaw-parity.md`): two-colour fill patterns as their mean
colour, stored rotations not at all, QuickTime `'PDF '` pictures as a grey outline, table
cells broken into lines and cut at the row height whatever their wrap flag, and the outline,
shadow, condense, extend and double-underline faces as plain text. Counts (feature census of
`cwk json`, public 349 files / private 1,367 AppleWorks 6 files):

| Feature | Public files (objects) | Private files (objects) |
|---|---|---|
| two-colour fill pattern (id 3–64) | 51 (121) | 14 (36) |
| two-colour line pattern | 22 (53) | 0 |
| rotated shape (rotation word ≠ 0) | 0 | 0 |
| wallpaper fill (fill kind 1) | 0 | 0 |
| QuickTime `'PDF '` picture | 0 | 2 (2) |
| spreadsheet cell with wrap on | 9 (273 cells) | 0 |
| condensed run (face 0x20) | 3 (23 runs) | 255 (1,700 runs) |
| extended run (face 0x40) | 8 (56 runs) | 12 (18 runs) |
| outline / shadow / double underline (face 0x8, 0x10, 0x2000) | 0 | 0 |

## Decision

1. **Patterns are tiled.** The 64 default patterns are kept as their rows
   (`clarisworks::pattern_rows`; coverage is now counted from them and equals the old
   table). A shape whose fill or line uses a two-colour pattern carries a `PatternFill`
   (rows, object colour, white) next to its mean colour: the PDF writer paints it as an 8×8
   point tiling pattern (krilla `Pattern`), the HTML writer as an SVG `<pattern>`; both are
   aligned to the page, as QuickDraw aligns patterns to the window. No size threshold: on
   the private set the tiles score the same as the mean colour (1,210 → 1,210).
2. **Rotation is a transform.** `ShapeItem.rotation` turns the whole shape (and its arrow
   heads) about the centre of its stored, unrotated bounds; the stored angle is
   counter-clockwise (libmwaw rotates by the negated angle). The CLI's per-zone SVG had the
   sign reversed and now agrees. Only shapes store a rotation in libmwaw's layout; no file
   of either set has one, so text boxes and pictures are not turned.
3. **Wallpapers keep a colour, not a texture.** The 20 built-in wallpapers are the
   application's artwork and are never stored in files; we do not copy them. Their fills use
   the representative colour libmwaw gives each (`wallpaper_colour`) instead of the object's
   own fill colour.
4. **`'PDF '` pictures are embedded as PDF.** krilla's `pdf` feature (`hayro-write` 0.7 and
   `hayro-syntax` 0.7, both MIT OR Apache-2.0, pure Rust, about 15,000 lines; the release
   `cwk` binary grows by 0.6 MB; no new top-level dependency, the krilla pin is unchanged;
   `make deny` passes) copies page 1 of
   the stored PDF into ours as a form XObject, scaled into the picture's frame. krilla
   checks embedded documents only when the whole output is finished, so each one is first
   embedded into a throw-away one-page document and only drawn when that finishes; others
   fall back to the stand-in. HTML cannot show a PDF under the viewer's sandbox
   (`default-src 'none'; img-src data:`: no `<object>`), and no permissive pure-Rust PDF
   rasteriser is small enough to bundle (hayro's renderer pulls a 2D pipeline), so HTML and
   Markdown show a light grey stand-in of the frame's size.
5. **Table cells follow their wrap flag.** Wrapping cells break into lines in their
   column; other cells stay on one line (anchored at their alignment's side) instead of
   being broken. Every cell's text is clipped to its rectangle (PDF clip path; HTML
   `overflow:hidden` box), or to the empty cells it spills over. Stored row heights are kept
   (the application does not grow rows for wrapped text); rows without a stored height grow
   to fit their wrapped cells.
6. **Extra faces.** Condense and extend add -1 / +1 point after every character
   (`TextStyle.letter_spacing`, libmwaw's letter spacing for bits 0x20 / 0x40), and the
   measure counts it, so lines break where the application's do; double underline (face bit
   0x2000, or bit 0x2 of the AppleWorks 6 run's second face word, `CharRun.line_face`) draws
   two bars; outline draws hollow letters, shadow hollow letters over a filled copy offset
   down-right (PDF stroke and fill; HTML `-webkit-text-stroke`, `text-shadow`).

## Consequences

- Private visual score (saved previews vs our page 1, 1,364 files): 1,210 (main) → 1,210
  (patterns, rotation) → 1,218 (faces) → 1,218 (tables) → 1,220 (PDF pictures: both files
  now match). Stored page counts matched: 1,202 → 1,213 of 1,360, all from condensed text.
  Public: visual 41 / 41, differential unchanged (298 text, 143 / 0 pictures, 90 tables, 341
  page setups).
- Patterned shapes are larger in PDF (one tile object per pattern and colour, shared).
- PDF pictures depend on krilla's embedding; a document krilla cannot take shows the
  stand-in, never a failed conversion.
- Not done: file-defined patterns (ids 65+ from the `PatternList`), wallpaper textures,
  rotation of text boxes and pictures, a raster of PDF pictures for HTML (done since: ADR
  0047 draws them with hayro for HTML, Markdown, SVG and PNG).
