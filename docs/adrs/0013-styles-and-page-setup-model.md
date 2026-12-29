# 0013. Styles and page setup: stored values, rulers by id

Status: accepted (2026-12-29)

## Context

A PDF renderer needs the page (size, margins, header and footer frames), the font of every
character run, its colour, and the paragraph format (alignment, indents, spacing, tabs) of every
paragraph. ClarisWorks spreads this over the DocHeader, the print record and DocInfo, a STYL
zone found through the end table (v4–6) or a ruler list in the header area (v1–3), and the
paragraph-run block of each text zone. libmwaw's output is not the stored data: it cuts 50 pt
from the right and bottom margins, uses the print record instead of the DocHeader for v5,
subtracts 28 pt from right indents, and subtracts list-label widths from left indents.

## Decision

- The model keeps **stored values** in points (`PageSetup`, `Ruler`) plus the raw print record.
  libmwaw's adjustments are documented (`docs/format/page-setup.md`, `styles.md`) and applied
  only in the differential, so a renderer can choose.
- **Rulers by id:** `Document.rulers` holds every ruler once, and each `ParagraphRun` carries
  the raw `style_ref` and the resolved `ruler_id` (`Document::paragraph_ruler`). This avoids
  copying a ruler into every paragraph and keeps the v4–6 style indirection (`StyleSheet`)
  visible.
- **Fonts:** `Document.fonts` is the stored table. `Document::font_name(font_id)` hides the
  difference between generations: an index in v4–6, a Mac font number in v1–3, with the classic
  numbers as fallback. `Document::font_encoding_hint` tells callers when a font implies Symbol,
  Dingbats, Japanese or Cyrillic text.
- **Colours** are resolved to `Rgb` from the built-in palettes, because no corpus file stores a
  palette. A stored palette would replace the defaults when one turns up.
- All code is in `crates/clarisworks/src/style/`, one module per structure, with no new
  dependency.
- A new differential, `reports/pages.md`, compares page setups with libmwaw's page span
  (`make page-oracle`, baseline `reports/pages-baseline.txt`).

## Consequences

`Document` is no longer `Eq` (it holds `f32`). Corpus results:

- Page setup: 341 of 345 files match libmwaw.
- Paragraph runs: 2876 of 2876 lists match.
- Rulers: 3320 rulers match in alignment and tabs.
- Font tables: 332 of 332 match.

Character styles (`CHAR`), list levels and stored palettes are not decoded yet.
