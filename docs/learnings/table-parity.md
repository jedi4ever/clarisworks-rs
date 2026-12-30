# Spreadsheet and database text against libmwaw, judged by AppleWorks's prints

The text differential (`make differential`, `reports/differential.md`) listed 44 spreadsheets
and databases whose text differs from libmwaw's `mwaw2text` (24 spreadsheets, 20 databases),
and the CSV comparison (`reports/tables.md`) two tables. Each one was classified against
the ground truth that outranks both programs: AppleWorks's own print of the public document
(emulator goldens, `docs/learnings/print-comparison.md`; the print's words from the
PostScript and, where needed, its page image), and where the print does not show the value,
the value the file stores (a calculation's saved result, checked against its formula).

Classes:

- **a, ours wrong**: fixed test-first (`crates/clarisworks/tests/table_parity_test.rs` with
  synthetic files, `table_parity_corpus_test.rs` on the corpus).
- **b, libmwaw wrong**: an upstream bug, listed in [upstream-issues.md](upstream-issues.md)
  and in the reviewed allowlist `reports/libmwaw-quirks.tsv` (ADR 0056).
- **c, formatting only**: both carry the same content, spelled differently; aligned where it
  costs nothing in AppleWorks's print.

## Result

| Class | Documents | What |
|---|---|---|
| a | 2, and part of 1 more | picture ids of multimedia fields printed as text (Photo Album, Product Brochure); errors as `#ERROR!` where AppleWorks prints `#DIV/0!` (Financial Statement Analysis) |
| b | 33, and part of 3 more | L17 zero formula results (31 documents), L6 flag-word values (4), L7 empty-text results (2, also the 2 CSV mismatches), L2 lost columns (1), L13 dates a day late (2), L18 errors as `nan` (1) |
| c | 6, and part of 2 more | database checkboxes: ours `TRUE`/`FALSE`, libmwaw `true`/`false` (AppleWorks draws a box) |

Exclusive counts: 2 a, 33 b, 6 c, 1 a+b, 2 b+c (44). After the fixes and the alignment, 8 of
the 44 match libmwaw (Photo Album, Product Brochure and the six checkbox databases); the other
36 differ only by reviewed libmwaw quirks.

| Measure | Before | After |
|---|---|---|
| text matches libmwaw (raw) | 298 / 346 | 306 / 346 |
| text matches or differs only by reviewed libmwaw quirks (adjusted) | – | 342 / 346 (the other 4 are the "Contained" drawings of L10) |
| spreadsheets / databases matching (raw) | 26 / 22 | 26 / 30 |
| tables matching `mwaw2csv` (raw / adjusted) | 90 / 92 | 90 / 92 / 92 of 92 |
| CSV cells compared, differing, only ours | 27027, 28, 909 | 27020, 28 (all L7), 902 |

The 7 fewer CSV cells are the picture ids no longer exported. AppleWorks-print scores: no
document worse, one better ("Print scores" below).

## Per document

Prefix agreement and word counts are from before the fixes; "words only ours / only libmwaw"
counts whitespace-separated words as multisets (`crates/differential/src/quirks.rs`). Print
ids are the public emulator goldens (`/tank/cwk/cwk-emu/goldens/public/<id>`).

| Document | Kind | Prefix agreement | Words only ours / only libmwaw (before) | Class | Cause | Evidence |
|---|---|---|---|---|---|---|
| dexvert/MEASURE.KITCHEN | Spreadsheet | 45% | 1 / 0 | b | L17: `=INT(...)` saved as 0 sent without value | no AppleWorks print (the emulator print failed); the cell's saved result is 0 |
| dexvert/Name & Address-Standard | Database | 55% | 4 / 0 | b | L17: calculation fields `=DAYOFYEAR`, `=MONTH` sent without value | saved 63, 3 and 67, 3 = day of year and month of 03/04/1961 and 03/07/1956; the printed layout does not show these fields |
| dexvert/Sales Report | Database | 35% | 3 / 0 | b | L6 (two Invoice Dates, flag word 0xDF00) and L17 (a Total of 0) | print f0014 is the report layout without dates; values are 1991 dates as in the other records |
| 3 Year Financial Comparison | Spreadsheet | 23% | 7 / 0 | b | L17: formula results of 0 sent without value | f0032: AppleWorks prints 7 zero values, ours 7, libmwaw 0 |
| Accounts Payable Aging | Spreadsheet | 89% | 2 / 0 | b | L17: formula results of 0 sent without value | f0033: AppleWorks prints 16 zero values, ours 16, libmwaw 14 |
| Asset Management | Database | 36% | 23 / 0 | b | L2: column zone of field 10 rejected, fields 10–16 lost | known (DEAD-ENDS "exact COLM length") |
| Break-Even Analysis | Spreadsheet | 54% | 4 / 0 | b | L17: formula results of 0 sent without value | f0047: AppleWorks prints 28 zero values, ours 28, libmwaw 24 |
| Calendar | Spreadsheet | 79% | 1 / 0 | b | L17: a leap-year test saved as FALSE sent without value | the cell lies outside the print range (A1:G38) of f0060 |
| Cash Receipts | Database | 0% | 26 / 0 | b | L6: Amount and Category with flag words 0xC07E, 0xC610 left empty | print f0062 is the intro layout; amounts and categories fit each record's payee and item (3.58 Cleaning Supplies for window cleaner) |
| Cashflow Statement | Spreadsheet | 26% | 16 / 0 | b | L17: formula results of 0 sent without value | f0064: AppleWorks prints 219 zero values, ours 219, libmwaw 203 |
| Checkbook Balancer | Spreadsheet | 42% | 7 / 0 | b | L17: formula results of 0 sent without value | f0072: AppleWorks prints 11 zero values, ours 11, libmwaw 4 |
| Checkbook and Ledger | Database | 4% | 16 / 10 | b+c | L17 (Running Total Cleared of 0); checkbox spelling | calc field `=IF(Cleared,Deposit-Payment,0)`; print f0073 shows no records |
| Contact Database | Database | 8% | 45 / 45 | c | checkboxes `TRUE`/`FALSE`, libmwaw `true`/`false` | AppleWorks draws checkboxes (no word); aligned |
| Credit Evaluation Table | Spreadsheet | 28% | 30 / 0 | b | L17: formula results of 0 sent without value | f0088: AppleWorks prints 30 zero values, ours 30, libmwaw 0 |
| Direct Mail Analysis | Spreadsheet | 19% | 9 / 1 | b | L17 and L13 (`=NOW()` 34156.953 written as the next day) | f0092: AppleWorks prints 18 zero values, ours 18, libmwaw 10 |
| Employee Leave Forms | Database | 44% | 10 / 0 | b | L17: weekly totals of 0 | calc fields summing five empty days |
| Event Schedule Database | Database | 37% | 13 / 0 | b | L6: start/stop dates and times, flag word 0xC162 | print f0102 is the intro layout; 1995 dates and times of day, stop after start |
| Expense Report | Spreadsheet | 22% | 0 / 7 | b | L7: empty-text formula results written as 01/01/00 | f0104 prints the Date cells empty, as ours |
| Family Medical Records | Database | 26% | 1 / 0 | b | L17: Patient Amount of 0 | calc field `=Treatment Amnt-Ins Paid Amount` |
| Family and Friends List | Database | 19% | 1 / 0 | b | L6: a Birthdate with flag word 0xC461 | print f0106 is the notes layout; 04/15/1955 |
| Financial Statement Analysis | Spreadsheet | 5% | 20 / 3 | a+b | ours: errors as `#ERROR!` (fixed: `#DIV/0!`); libmwaw: L17 (17 zero results), L13, L18 (`nan`) | f0114 page 14 prints `3900 #DIV/0!` and `296 #DIV/0!`; 27 zero values printed, ours 25, libmwaw 8 |
| Gradebook | Spreadsheet | 80% | 3 / 0 | b | L17: formula results of 0 sent without value | f0133: AppleWorks prints 14 zero values, ours 14, libmwaw 11 |
| Home Budget | Spreadsheet | 49% | 8 / 0 | b | L17: formula results of 0 sent without value | f0136: AppleWorks prints 51 zero values, ours 51, libmwaw 43 |
| Home Inventory CWK | Spreadsheet | 1% | 30 / 0 | b | L17: formula results of 0 sent without value | f0137: AppleWorks prints 30 zero values, ours 30, libmwaw 0 |
| Investment Tracker | Spreadsheet | 94% | 120 / 0 | b | L17: formula results of 0 sent without value | f0142: AppleWorks prints 122 zero values, ours 121, libmwaw 1 |
| JIAN Income Statement | Spreadsheet | 18% | 10 / 0 | b | L17: formula results of 0 sent without value | f0145: AppleWorks prints 131 zero values, ours 70, libmwaw 60 (AppleWorks also rounds small values to `0`, `-0`) |
| Job Search Database | Database | 5% | 42 / 42 | c | checkbox spelling | aligned |
| Launch Schedule and Budget | Spreadsheet | 19% | 183 / 0 | b | L17: formula results of 0 sent without value | f0154: AppleWorks prints 184 zero values, ours 184, libmwaw 1 |
| Library Loans | Database | 7% | 6 / 6 | c | checkbox spelling | aligned |
| Loan Calculator | Spreadsheet | 72% | 61 / 0 | b | L17: formula results of 0 sent without value | f0168: AppleWorks prints 61 zero values, ours 61, libmwaw 0 |
| Membership Database | Database | 15% | 19 / 19 | c | checkbox spelling | aligned |
| Messages | Database | 19% | 28 / 28 | c | checkbox spelling | aligned |
| Operating Budget-Company | Spreadsheet | 12% | 26 / 0 | b | L17: formula results of 0 sent without value | f0198: AppleWorks prints 182 zero values, ours 182, libmwaw 156 |
| Party & Wedding Planning | Database | 12% | 19 / 12 | b+c | L17 (Number Awaiting RSVP of 0); checkbox spelling | calc field; print f0208 shows no records |
| Personal Finance Statement | Spreadsheet | 67% | 2 / 0 | b | L17: formula results of 0 sent without value | f0212: AppleWorks prints 4 zero values, ours 4, libmwaw 2 |
| Photo Album | Database | 43% | 2 / 0 | a | ours printed the multimedia field's picture id (1, 2) as text | AppleWorks shows the picture, libmwaw sends no text; fixed |
| Product Brochure | Database | 24% | 5 / 0 | a | ours printed the multimedia field's picture id (1–5) as text | as Photo Album; fixed |
| Retail Merchandising Budget | Spreadsheet | 23% | 53 / 0 | b | L17: formula results of 0 sent without value | f0235: AppleWorks prints 61 zero values, ours 61, libmwaw 8 |
| Sales Rep Tracking Report | Spreadsheet | 99% | 2 / 0 | b | L17: formula results of 0 sent without value | f0238: AppleWorks prints 2 zero values, ours 2, libmwaw 0 |
| Sales and Marketing Budget | Spreadsheet | 10% | 202 / 0 | b | L17: formula results of 0 sent without value | f0239: AppleWorks prints 1161 zero values, ours 1158, libmwaw 956 |
| Student Database | Database | 30% | 2 / 2 | c | checkbox spelling | aligned |
| Time and Service Billings | Database | 2% | 2 / 0 | b | L17: Amount of 0 | calc field `=ROUND(Hours Billed*Rate,2)` on a record without hours |
| Timecards | Database | 28% | 14 / 0 | b | L17: Work Hours 3–7 of 0 | calc fields over empty times; print f0255 is the intro layout |
| Timesheet | Spreadsheet | 36% | 9 / 21 | b | L7 (Daily Totals written as 00:00:00) and L17 (9 zero sums) | f0256 prints the Daily Totals cells empty, as ours |

## Findings

- **Zero formula results (L17).** libmwaw sends a formula cell whose saved result is 0 (or
  FALSE) with its formula and value type but no value (`mwaw2raw`: `librevenge:value-type:
  currency` without `librevenge:value`), so text and CSV leave it empty; date and time
  formatted zeros are kept (`Timesheet`'s 00:00:00 rows). In every spreadsheet the cells only
  ours prints are exactly the formula cells with a zero result (`cwk json`: 823 formula
  zeros over 23 sheets; the constant zeros libmwaw keeps match its own zero count), and
  AppleWorks prints them all (`$0.00`, `0.00%`, `0`): its zero count equals ours in every
  printed sheet except where it also rounds small values to `0`. Database calculation fields
  behave the same, and in `Name & Address-Standard` libmwaw drops non-zero calculation
  results too (cause not found).
- **Picture ids (ours, fixed).** A multimedia field stores the id of its record picture
  (`Database::record_picture`); plain text, Markdown and CSV wrote it as a number. They now
  leave it empty, as libmwaw; layouts still draw the picture.
- **Error results (ours, fixed; libmwaw L18).** An error cell stores a code byte; code 2 is a
  division by zero, which AppleWorks prints `#DIV/0!` (the only error code in the corpus),
  centred in a general cell (x 237–270 in a column from about 216 to 289); we wrote
  `#ERROR!` for every code, left-aligned, and libmwaw writes `nan`. Ours now prints
  `#DIV/0!` centred (x 236.5–269.6) in PDF, HTML and SVG. Other codes keep `#ERROR!` until a
  file shows their text.
- **Checkboxes (formatting).** libmwaw's text spells database checkboxes in lower case and
  spreadsheet booleans in upper case; AppleWorks prints `TRUE`/`FALSE` in sheets and draws a box
  in layouts. Our plain text now spells checkboxes as libmwaw (`render.rs` `Style::Text`); CSV
  keeps `TRUE`/`FALSE`.
- **Flag-word values (L6).** Database numbers whose flag word has the high nibble 0xC or 0xD
  (0xC07E, 0xC162, 0xC461, 0xC610, 0xDF00 in the corpus) are 80-bit numbers like those with
  0x8000; libmwaw leaves them empty. Their values fit their records (amounts and categories
  of `Cash Receipts`, 1995 event dates with stop after start, a 1955 birthday); the printed
  layouts of these templates show no records, so no print confirms them yet.
- **Empty-text results (L7).** `Expense Report`'s date cells and `Timesheet`'s Daily Totals hold
  `=IF(x=0,"",x)`-style formulas whose saved result is empty text; AppleWorks prints them empty
  (f0104, f0256), libmwaw writes `01/01/00` / `00:00:00`.

## Print scores

AppleWorks's prints, scored per document with `tools/emulator/compare.sh` (same page count,
mean layout difference, words found in order), main before this work against the branch:

| Set | Documents | Before: same pages, layout, words | After |
|---|---|---|---|
| public spreadsheets | 50 | 49, 0.204, 0.827 | 49, 0.204, 0.827 |
| public databases | 44 | 44, 0.154, 0.956 | 44, 0.154, 0.956 |
| private (AppleWorks 6 word processing) | 800 | 799, 0.058, 0.987 | 799, 0.058, 0.987 |

No document got worse. One got better: `Financial Statement Analysis` (layout 0.1147 →
0.1145, words 0.849 → 0.851; page 14 words 0.967 → 1.0). The text fixes change no print: the
writers draw checkboxes as boxes and multimedia fields as pictures, never as their values.

## How to repeat

`make differential` writes both reports and fails on a stale allowlist entry (a listed file
that now matches, or differs by other words or cells than were reviewed). To review a new
difference: compare `cwk text` with `corpus/oracle/<file>.txt` word by word, look the
differing cells up with `cwk json` (formula, saved result, field kind), and check what
AppleWorks prints for them (goldens: `page-*.words.tsv`, page images); only then add the file
to `reports/libmwaw-quirks.tsv` with the issue and the reason.
