# 0062. Spreadsheets printed closer to AppleWorks: spill across pages, headers, hairlines

Status: accepted (2026-12-31)

## Context

Against AppleWorks 6's own prints of the 50 public spreadsheets (ADR 0031), spreadsheets were
the weakest kind: 49 of 50 page counts, mean layout difference 0.204, 0.827 of AppleWorks's
words found in order (word processing 0.116 / 0.979, drawings 0.056 / 0.982, databases
0.154 / 0.956). Ranking the documents by their share of the gap (pages × layout, missed
words) and comparing the worst pages by eye, AppleWorks above ours, with the goldens' word
positions and the PostScript's clip rectangles and line widths, gave these causes (pages of
the 250 scored; a page can have several):

| Cause | Evidence | Pages |
|---|---|---|
| Measurement: spilling text is drawn once per cell it covers and txtwrite lists every copy; text continued from the previous band starts off the page | `(word, x0, baseline)` repeats; words at negative x | about 90 |
| Spilling text not continued on the next column band's page (and run on to the content edge on its own) | `Sales and Marketing Budget` row 1 over E–F on page 2 | about 60 |
| Footer and header in the margin, the cells not below the header, the date field `12/29/26` instead of `December 29, 2026` | `Home Inventory` (28 pages: every even page scored 1.0), `Event Budget`, `Writing Styles Matrix`, `Event Schedule` | 37 |
| Borders 1-point lines where AppleWorks strokes `.008 lw` hairlines; headings flat where AppleWorks draws raised buttons | `Launch Schedule`, `Event Budget` PostScript | most |
| A row may end 1 point above the text area's bottom, not 2 | `JIAN Invoice`, `Home Budget` breaks | 8 documents |
| Printing to the cell table's recorded extent instead of the last stored cell | `Fin Ratio Analysis` prints row 66, not 67 | 2 |
| Times printed `07:30` and code 10 as a general number | `Weekly Planner`: `7:00 AM`, `7:30`, `1:00` | 7 |
| Objects of a range starting below row 1 not moved up, objects above it printed | `Weekly Planner` "Morning" boxes 4 rows low, its title printed | 7 |
| Objects below the first page height split by the document's page height | `Event Budget` chart on page 2 at the top | 1 |
| Text boxes print their border | `Event Budget`, `Gradebook` note boxes | 3 |

## Decision

1. **Measure what prints.** `compare_pages.py` counts a word AppleWorks draws again at the same
   place once and leaves out words wholly left of or above the page (or right of it, unless
   the page was printed scaled), `tools/emulator/aw_words.py`. Both numbers are reported.
2. **Spill across bands.** A printed sheet's spilling text stops at its band's last column
   and the same text block is drawn again on the next band's page, from its cell's place left
   of the page and clipped to the empty cells it covers there (`build/table_spill.rs`).
3. **Headers and footers in the text area.** A spreadsheet's header and footer print inside
   the text area like word processing's (ADR 0052, stored frame heights); the cells start
   below the header and end above the footer (`build/sheet_running.rs`). Date fields print in
   the document's date format (Preferences > Text), one byte in the header area: offset 296
   in generation 5, 348 in AppleWorks 6 (`PageSetup::date_format`; 36 of 36 public and 80 of
   82 private prints with a date field agree).
4. **Lines as AppleWorks strokes them.** Cell borders and the print frame are hairlines; a
   heading cell is a grey button with 1-point white top and left, 0.533 grey bottom and right
   edges and black 1-point separators.
5. **Pagination and extent.** A row fits when it ends at most 1 point above the bottom; without
   a print range the sheet prints to its last stored cell within the document size.
6. **Times, objects, text boxes.** Printed times have no leading zero and codes 10 and 11 are
   12-hour times; objects are placed from a print range's first cell and left out when their
   centre lies outside it; objects of a printed spreadsheet lie on one strip from A1 (the
   cells' pages place them); a spreadsheet's text boxes print their border, not their fill.
   Paint frames inline in text (the stationery databases' toolbar icons) print.

## Consequences

Public spreadsheets: same page count 49 → 49, layout 0.204 → see `print-comparison.md`
("Spreadsheet fidelity", ADR 0062) for the final numbers per kind and per document. CSV,
plain text and the differential's table comparison do not change (the print spellings are
`Cell::shown_text` only). Open: the gen-2 database whose field font numbers AppleWorks prints
in other faces (`Medical CW2DBase`, 361 pages), pictograms, text boxes' text layout in sheets,
landscape stationery printed portrait (ADR 0039).
