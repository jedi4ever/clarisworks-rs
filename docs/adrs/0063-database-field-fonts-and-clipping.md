# 0063. Database field fonts and clipping as AppleWorks prints them

Status: accepted (2026-12-31)

## Context

After ADR 0044 the 44 public databases matched AppleWorks 6's page counts (44 of 44) at a
mean layout difference of 0.148 and 0.956 of its words found in order. One document held
most of the gap: `Medical CW2DBase` (generation 2, 1,083 records, 361 of the 486 pages,
87 % of the layout gap, 82 % of the missed words). Its field objects store font number 14
(Bookman) at 10 or 12 points; AppleWorks prints every value in Helvetica 12, some bold
(`%%DocumentFonts: Times-Bold Helvetica Helvetica-Bold`; the labels, font numbers 20/21, print
in Times as stored). Values longer than their box were missing from our page: AppleWorks
draws the next line too, cut at the box's bottom (the top of its letters shows, and the
words are in its print).

## Evidence

Patched copies of public files printed in the emulator (`tools/emulator/print_batch.sh`;
generators and PostScript stayed on tatoine):

| Variant | AppleWorks prints |
|---|---|
| `Medical CW2DBase`, field objects' font set to 20, 21, 33, or another face | values still Helvetica 12, the same faces |
| `Medical CW2DBase`, field objects 18 points | values still Helvetica 12 |
| `Dark Side` (generation 2, also holds styled values), field fonts patched | values Helvetica 12 |
| `Ladies.db` (generation 2, no styled values), field fonts patched | the patched font and face (`Times-Bold`, `Times-Roman`) |
| `Carnet d'adresses` (generation 2, no styled values), field font 14 | Helvetica: Bookman is not installed in the emulator's System Folder, so this is font substitution, not the rule above |

So the field object's font is not what changes; what `Medical CW2DBase` and `Dark Side` share
is text values stored with their own style runs (flag word top nibble 2; libmwaw's
`DBCHNK ... string2` with a `Font-F0` record; 273 of `Medical`'s values). The face follows a
sequence, not the field: per value drawn, the PostScript selects the font of the field drawn
*before* it. Tested against the 9,047 values of the print (`words.tsv` matched to field boxes):

| Rule for the face | Values matching |
|---|---|
| The field object's own face | 6,454 |
| The face of the previous non-empty field drawn (across records and pages) | 8,928 |
| ... and a styled value prints plain and passes plain on | **8,985** |
| ... and a value of several lines ORs the faces | 9,041 (not taken: an extra rule for 56 values) |

Clipping: every public database print opens its page with `gS 0 0 W H rC`, the printer's
imageable area. `notsort.db` and `Ladies.db` place their name column 21 points left of it
(it prints cut) and a header title above it (it does not print); their print record stores
0 dpi vertically, so the imageable area was not read.

## Decision

1. The parser records which values carry their own style runs (`Database::styled_values`).
2. In a generation 2–3 database holding such values, every field value prints in Helvetica
   12 with the face carried as above (`build/db_field_style.rs`); other databases keep the
   field object's font (unchanged).
3. A value longer than its box prints every line, clipped to the box's bottom (and 36
   points around its other sides), as AppleWorks's clip does (`build/db_value_text.rs`).
4. A printed database page is clipped to the print record's imageable area; a record with
   one resolution 0 uses the other for it (`page_setup::imageable_area`,
   `build/db_page_clip.rs`). Text crossing a side is cut; shapes and pictures print whole.
   Page breaks keep the stored margins: using the insets for them too made `notsort.db`
   one record a page short (0.151 → 0.299, rejected).

## Consequences

Public databases (44): layout 0.148 → **0.045**, words 0.956 → **0.993**, pages 44/44.
`Medical CW2DBase` 0.174 → 0.039 (words 0.951 → 1.000), `notsort.db` 0.152 → 0.025,
`Ladies.db` 0.242 → 0.024, `ClarisWorks AppleEvents List` words 0.957 → 0.965; `Making a
Presentation` 0.092 → 0.106 (its last page: AppleWorks prints that record smaller, so its
long value fits; ours now shows the clipped lines, words 0.62 → 0.99 on that page). Other
kinds and the private set: unchanged (`docs/learnings/print-comparison.md`).

Left: `Dark Side` (0.255) and `Collection` (0.17): the emulator's LaserWriter replaced their
print records (stored imageable insets 18–20 points, printed 30/31), which moves `Dark
Side`'s records 11 points down and cuts `Collection`'s title; both depend on the printer, not
the file. `差込データ` (Shift-JIS label layout), `Family and Friends List` (a PICT of text),
the introduction layouts' tool icons.
