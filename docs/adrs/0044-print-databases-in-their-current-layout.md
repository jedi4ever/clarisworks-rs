# 0044. Print databases in their current layout

Status: accepted (2026-12-30)

## Context

AppleWorks 6's own prints of the 44 public databases (ADR 0031) matched ours on 8 page
counts, with a mean layout difference of 0.691 and 0.259 of AppleWorks's words found in
order. We drew every database as a table of all fields, with every layout's graphics drawn
over it; AppleWorks prints the document's **current layout**: 27 print one page although
they hold several records (introduction layouts, reports that fit), 10 one record per page,
6 several records per page, 1 a single record.

Byte experiments on the public files against the PostScript (`docs/format/database.md`)
decoded what printing needs:

| Stored | Where | Evidence |
|---|---|---|
| layouts: graphics zone, parts (kind, sort field, height) | lists after the cell table | all 44 decode; parts are top to bottom |
| the current layout | first word of the database zone's window record (+72 / +96) | 6 documents store 1, 3 or 7 and print exactly that layout |
| print order and found set | the record list after the layouts | `Cash Receipts`: 17 rows, 11 listed, 11 printed; `Membership Database`: 8 rows, 4 printed |
| a field object's field, font and format | type-specific bytes of graphics record type 10 (v1–3 inline, v5 a style id) | `$3,190`, `29` centred, `$68.85` right in the prints |

## Decision

- The parser reads the layouts, the current layout, the record order and the field objects
  (`Database::layouts`, `current_layout`, `record_order`, `layout_fields`; `PartKind`,
  `LayoutPart`, `DatabaseLayout`, `LayoutField`), formats a value as a field object prints
  it (`Database::printed_value`, `printed_number`) and evaluates summary fields over a group
  (`Database::summary_value`: `SUM`, `COUNT`, `AVERAGE`, `MIN`, `MAX` of a field and
  arithmetic on them). `PageSetup::margins_again` keeps the `DocHeader`'s second top/left.
- The renderer prints a database document with decoded layouts in its current layout
  (`build/db_items`, `db_pages`, `db_field`, `db_widgets`, `db_clip`): header and footer per
  page, body per listed record, sub-summaries on sort-field groups, grand summaries, each part
  cut to its band, fields in their font and format, checkboxes and pop-up menus as AppleWorks
  draws them. A database without decoded layouts (generation 6, none in the corpus) keeps
  the table.
- CSV, Markdown, plain text and the differential keep the table of all records in table-row
  order: they are the data, not the print. HTML, SVG and PNG follow the PDF's pages.

## Consequences

- Public databases: same page count 8 → 44 of 44, mean layout 0.691 → 0.160, words in order
  0.259 → 0.955 (`docs/learnings/print-comparison.md`). Other kinds unchanged.
- Open: List view (no public database prints in it; the window record's second word is not
  decoded), labels layouts printed across (`columns` is read, no current layout uses it),
  PICT pictures of text (`Family and Friends List` notes), inline pictures inside text frames
  of introduction layouts, missing fonts that AppleWorks's emulator replaced (Bookman →
  Helvetica in `Medical CW2DBase`), the document footer of `Sales Report` (AppleWorks puts it
  inside the text area with a long date), generation 6 field objects.
