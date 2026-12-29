# 0014. Graphics zones, the zone graph and libmwaw's reading order

Status: accepted (2026-12-29)

## Context

Text boxes, headers, footers and drawings are placed by graphics zones (`DSET` kind 0).
Without them `plain_text` returned the body only: 32 word-processing files were
"Contained" and 53 drawings had libmwaw's text in another order. Ordering frames by type or
file position topped out at 115 of 154 (DEAD-ENDS). libmwaw walks the zone graph from its
roots and sends each object; some groups it turns into generated pictures, whose text then
never reaches its text output.

## Decision

1. **Find graphics zones by scanning `DSET` tags** (as ADR 0005), accepting a zone only
   when its size equals 12 + header + N × record size exactly. A sequential zone walk is not
   needed: every one of libmwaw's 10 821 object records is found at the same offset.
   Records are read through a sub-reader bounded by the record; data blocks after the zone
   are length-checked.
2. **Model**: `Document.graphics: Vec<GraphicsZone>`; `GraphicObject { bounds, kind,
   z_order, page, style, … }`; `ObjectKind` resolves zone links to `TextFrame`, `Group` or
   `Zone { kind }` using the kind byte of every zone in the file (one `ZoneKind` for the
   whole crate). Page geometry is `Document.page` (ADR 0013); colours are the shared
   `Rgb` from the default palette; tokens are `TextFrame.tokens` (ADR 0009) and sections
   `TextFrame.sections`.
3. **Zone graph** (`layout/`): fathers from object links, text tokens and section
   header/footer ids; roots in libmwaw's order; roles (body chain, header, footer, frame,
   footnote, table, master page). Walks keep visited sets so cyclic links cannot loop.
4. **Reading order** follows libmwaw's send order for word-processing and drawing
   documents: master page once per page, root groups' objects in record order (groups
   recurse; consecutive same-page objects that libmwaw would draw as one picture are
   consumed), first-span headers/footers, the body, inline groups and footnotes (`[n]`
   mark in place, note text after the paragraph), merge fields (`«name»`), then every
   remaining text zone in id order. Spreadsheet and database documents print their grid
   (ADR 0011, 0012); other kinds print the body, or every frame no token shows.
5. **Layout** (`Document::layout()`) places every object on pages in absolute points for
   renderers; `cwk svg` renders it in the CLI crate (no new dependency; base64 is 20 lines)
   and `clarisworks-render` places frames, shapes and pictures from it (hooks 7–9).
6. **Limits**: `parse_with` caps the total graphic objects (`Limits::max_graphic_objects`,
   default 2^18), checked after each zone.

## Consequences

The differential rose from 159 to 249 of 346 files (word processing 112 → 153 of 154,
drawings 46 → 95 of 99); merged with the token and table work it is 287 (all 154
word-processing files). The reading order copies libmwaw's behaviour, including dropping
text libmwaw draws into pictures; a renderer that wants all text uses `layout()` instead.
The rules live in `layout/picture_rules.rs` and are cited per function.

## Update: fills and arrow heads in the renderer (feat/graphics2)

Gradient ids resolve against a built-in table of 32 gradients (facts from libmwaw's default
list) and the document's own list in the `STYL` zone; the renderer draws them as real PDF
shadings and SVG gradients, keeping the mean colour as the plain fill for anything that
cannot. Rectangular gradients are drawn as radial ones (no rectangular shading in PDF or
SVG). Arrow heads have no stored size and are drawn as triangles that grow with the pen.
Spreadsheet cell fills follow the cell's style to its `GRPH` record. Private visual score
1128 → 1132 of 1364 (`docs/learnings/visual-checks.md`).

