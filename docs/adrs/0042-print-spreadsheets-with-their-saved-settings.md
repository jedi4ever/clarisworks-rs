# 0042. Print a spreadsheet the way its saved print settings say

Status: accepted (2026-12-30)

## Context

AppleWorks 6's own prints of the 50 public spreadsheets (ADR 0031) matched ours on 35 page
counts, with a mean layout difference of 0.594 and 0.256 of AppleWorks's words found in
order. Our PDF drew every spreadsheet as a plain grid: from A1 to the last cell with text,
grey grid lines, no headings, column bands printed down first, text centred in its row.

AppleWorks prints what the document says (byte experiments on the public files against the
printed PostScript, `docs/format/tables.md`, "Print settings"):

| Saved in the spreadsheet zone | Public documents | What AppleWorks prints |
|---|---|---|
| display flags: row headings, column headings, cell grid | 27, 28, 5 of 50 | grey heading bands with row numbers and column letters; the dotted grid only when on (45 have it off) |
| print range (top-left, bottom-right) | 16 | only that range (a single cell is the cursor, not a range) |
| document size, cell table bounds | 50 | without a range: A1 to the cell table's last row and column within the document size, empty rows included |
| default row height | 9 not 14 points | rows the height list does not name |
| row page breaks (a list after the row heights) | 3 | a new page at each listed row |
| cell borders (`CELL` byte 13: left 1, top 2, right 4, bottom 8) | 43 | 1-point black lines |
| page order | all 35 multi-page prints | across first: page 2 is the next columns of the same rows |
| drawn objects (charts, text boxes) | e.g. Mortgage Analyzer | on the page that shows their place in the sheet, after the cells; the print area reaches them |

Text sits on the row's bottom (baseline = bottom − descent), right-aligned text runs left
over empty cells, general numbers take thousands separators when the format asks, and the
five date formats print as `8/2/01`, `Jul 7, 1997`, `July 7, 1997`, `Mon, Jul 7, 1997`,
`Monday, July 7, 1997`.

## Decision

- The parser reads the print settings of generation 4–5 spreadsheets (`Spreadsheet::print`,
  `SheetPrint`; `row_breaks`; `CellFormat::borders`). Other generations, whose offsets the
  corpus cannot confirm, keep `None` and the old table.
- The renderer prints a spreadsheet with settings from them (`build/sheet_print_grid`,
  `table_headings`, `table_pages`, `table_borders`, `sheet_objects`): range, headings, grid,
  borders, default row height, page breaks, across-first order, objects on their page.
- `Cell::shown_text` (PDF, HTML, Markdown) prints dates and general thousands as AppleWorks
  does; CSV keeps libmwaw's date patterns and exact general numbers, so `cwk table` and the
  differential's table comparison do not change.
- Markdown keeps the trimmed table (`main_table_grid`): it is a reading copy, not a print.

## Consequences

- Public spreadsheets: same page count 35 → 49 of 50, mean layout 0.594 → 0.211, words in
  order 0.256 → 0.820 (`docs/learnings/print-comparison.md`). Other kinds unchanged.
- 10,984 of AppleWorks's 41,524 spreadsheet words are drawn twice or more at the same place
  (spilling text is drawn once per cell it covers, each clipped): almost all of the words
  still "missed" are this repetition, which we do not copy (it would duplicate the PDF's text).
- Open: four landscape stationery files print portrait in the emulator (their print record
  is replaced by LaserWriter's defaults, ADR 0039); column page breaks (none in the corpus);
  charts are not drawn; generation 6 spreadsheets need a corpus to confirm the offsets.
