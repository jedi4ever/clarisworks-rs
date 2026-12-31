# Spreadsheets and databases

Parser module: `crates/clarisworks/src/table/`. All integers big-endian.

Sources: **OFV** (Old File Viewer byte-layout note,
<https://old-file-viewer.bobpritchett.com/docs/clarisworks-format>), **libmwaw**
(`ClarisWksSpreadsheet::readSpreadsheetZone`, `ClarisWksDatabase::readFields` /
`readDefaults`, `ClarisWksDbaseContent::readContent` / `readColumnList` / `readColumn` /
`readRecordList` / `readRecordSSV1` / `readRecordSS` / `readRecordDB` / `readFormula`, and the
`DBCHNK` / `DatabaseField` entries of the full-debug `mwaw2raw` dump), **corpus** (the 349
sample files; tables exist in 109 of them: 73 spreadsheets, 44 databases; generations 1, 2, 4
and 5; no AppleWorks 6 table in the corpus).

## Owning zone

A `DSET` zone whose kind byte (tag +20) is 2 (spreadsheet) or 3 (database) owns one cell
table, stored after the zone (OFV). The parser gives each `CTAB` to the last table `DSET`
that ends before it, one table per zone (corpus: 117 tables, no conflicts). The zone number at
tag +22 is 1 for the document's own table; other numbers are spreadsheet frames inside other
documents (corpus: 109 files with tables, 117 tables).

For a database, the field directory starts right after the `DSET` zone (OFV, libmwaw
`readFields`; corpus: holds for all 44 databases).

## Cell table: `CTAB`, `COLM`, `CHNK`

| Offset | Size | Meaning | Source |
|---|---|---|---|
| 0 | 4 | length of the whole cell table, counted from this word | libmwaw `readContent`; corpus |
| 4 | 2 | 1 | corpus (every table) |
| 6 | 4 | `0x408`: length of the root body | OFV ("1038-byte body") |
| 10 | 4 | `CTAB` | OFV |
| 14 | 2 | largest column index (< 256) | libmwaw `DBCTAB` "Ncols"; corpus: no cell beyond it |
| 16 | 2 | largest row index | corpus: no cell beyond it (48 604 cells) |
| 18 | 4 × 256 | one marker per column; 0 = column absent | OFV |

The root is followed, for each present column in order, by a `COLM` zone and its chunks:

- `COLM`: length (4), `COLM`, first and last 64-row group (2 + 2), then one 4-byte marker per
  group; the length is `8 + 4 × groups` (OFV; corpus: holds for every column but one, which has
  16 more bytes after its single marker; its chunk follows the length, see DEAD-ENDS
  "Requiring an exact COLM length"). The parser requires at least `8 + 4 × groups`.
- For each non-zero group marker a `CHNK`: length (4), `CHNK`, cell count (2), payload capacity
  (2), 4 bytes not decoded, 64 cell offsets (2 each, at chunk +12; 0 = no cell in that row), the
  payload from +140. Offsets are relative to the `CHNK` tag; the length is `140 + capacity`
  (OFV; corpus: holds for every chunk). Row = group × 64 + index.

Markers are memory handles saved with the file; only zero / non-zero is meaningful (OFV
"presence markers"). The parser takes a cell's room as the bytes up to the next cell start in
the chunk. At most 2^20 cells are read per table.

## Spreadsheet cells

Generations 1–3 (libmwaw `readRecordSSV1`; corpus: 1 spreadsheet, 996 cells):

| Offset | Meaning |
|---|---|
| 0 | high nibble: value kind; low nibble: number format |
| 1 | flags: 0x01 six style bytes follow, 0x02 locked; high nibble digits |
| 2 or 8 | the value |

Generations 4–6 (libmwaw `readRecordSS`, OFV "gen 4 cell header"; corpus: 72 spreadsheets,
33 897 cells): size (2, bytes after this word), kind (1), format (1), style id (2), value.

Value kinds (OFV, libmwaw):

| Kind | Value |
|---|---|
| 0 | 16-bit integer |
| 1 | 32-bit integer |
| 2 | 80-bit extended number (10 bytes) |
| 3 | Pascal text |
| 4 | formula, then its saved result |
| 5 | boolean byte; 6 error code byte (libmwaw; corpus: only as formula results; code 2 = division by zero, printed `#DIV/0!` by AppleWorks in `Financial Statement Analysis`, centred in a general cell; other codes are shown as `#ERROR!` until a file shows their text) |
| 7 | blank (formatting only) |
| 8, 9 | blank: text from a neighbour overflows into the cell (OFV) |

Formula, generations 4–6: result kind (1), a byte, token length (1), tokens, one byte, then the
result value of the result kind. Generations 1–3: token length (1), tokens, padding to an even
offset, a two-byte header whose high nibble is the result kind, the result (corpus: 97 formulas
in `MEASURE.KITCHEN`, all decoded).

## Cell formats

How a cell shows its number. Generations 4–6: the cell's style word (cell +4) is a style
lookup id; the style definition (`STYL` list of the style zone, word at +20) indexes the
`CELL` list, whose records (18 bytes or more) hold:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 6 | three words, not decoded |
| 6 | 4 | four bytes, not decoded |
| 10 | 1 | format code |
| 11 | 1 | decimal digits |
| 12 | 1 | alignment: 0 general, 1 left, 2 centre, 3 right |
| 13 | 1 | borders (0–15; drawn by the graphics work) |
| 14, 15, 16, 17 | 1 each | 1 = thousands separators, negatives in parentheses, wrap, locked |

Format codes (v4–6): 0 general, 1 currency, 2 percent, 3 scientific, 4 fixed, 5–9 dates
(`%m/%d/%y`, `%B %d, %y`, `%B %d, %Y`, `%a, %b %d %y`, `%A, %B %d %Y`), 10–11 not named,
12–15 times (`%H:%M`, `%H:%M:%S`, `%I:%M %p`, `%I:%M:%S %p`). Generations 1–3 keep the code
in the low nibble of the cell's first byte, with the times as 10–13 in the order
`%I:%M %p`, `%I:%M:%S %p`, `%H:%M`, `%H:%M:%S`; the flag byte has thousands (0x08),
parentheses (0x04), lock (0x02) and the digits in its high nibble. Sources: libmwaw
`ClarisWksStyleManager::readCellStyles`, `ClarisWksDbaseContent::readRecordSS`,
`readRecordSSV1`; corpus: 56 public files have a non-general cell style; the CSV of all 90
matching tables still matches `mwaw2csv` with the formats applied. The date and time
spellings are libmwaw's patterns; how ClarisWorks itself spells them (abbreviations, zero
padding) is not verified.

Wrap (byte 16) in the PDF/HTML table (ADR 0030): a wrapping cell breaks its text into lines in
its column and never spills; any other cell keeps its text on one line, anchored at its
alignment's side. Every cell's text is clipped to its cell (or the empty cells it spills
over). Stored row heights stay as stored (the application does not grow a row for wrapped
text); rows without a stored height grow to fit their wrapped cells. Public corpus: 273
wrapping cells in 9 files (5 of them spreadsheet documents); private set: none.

`Cell.format` holds the resolved format (`CellFormat`: `NumberFormat`, digits, thousands,
parentheses, `CellAlignment`, wrap, lock) and `Cell.style` the stored style word (`None` in v1–3). Writers:
`cwk table` (CSV) and the PDF/HTML table show the number as ClarisWorks does
(`Cell::shown_text`: `$1,234.00`, `42.53%`, `1.23e+03`, `(5.0)`, `01/19/98`, `04:30 PM`;
general numbers stay exact in CSV and `%g` in PDF); `cwk text` writes them as libmwaw's text
output does (`%g` with a `$` or `%` suffix, dates `MM/DD/YYYY`). Dates show the day of the
value (a value with a time of day is not rounded up; libmwaw rounds,
[upstream L13](../learnings/upstream-issues.md)).

## Cell fonts

A v4–6 cell's style definition also names a character style (word at +18, an index into the
style zone's `CHAR` list). `CHAR` records are 20 bytes: a word, six words not decoded, the font
id (index into the font table), the face bits, the size in points and a palette colour index.
Source: libmwaw `ClarisWksStyleManager::readStyleFonts`, `readFont`; corpus: 20-byte records
in all 332 v4–6 files; libmwaw gives cells a non-default font in 48 public and 7 private files
(bold, colours such as the stationery's blue input cells). Model: `Cell.font` (a `CharRun`);
the PDF/HTML table draws the cell text in it, rows as high as their largest text when no
height is stored.

## Column widths and row heights

- **Widths:** 256 bytes inside the spreadsheet `DSET` zone, from tag +76 (generations 2–5) or
  +72 (generations 1 and 6), one per column in units of 2 points (36 = one inch, the default).
  libmwaw `ClarisWksSpreadsheet::readSpreadsheetZone` (offsets; it sends twice the byte as the
  width); corpus: our widths equal libmwaw's emitted widths in all 50 spreadsheet documents it
  converts.
- **Heights:** a record list (`ClarisWksStruct` header, 4-byte records) right after the cell
  table: row (i16) and height in points (i16). Rows not listed are 14 points high; a height of
  0 hides the row. libmwaw `readRowHeightZone`; corpus: equal to libmwaw's emitted heights in 49
  of 50 documents, the 50th (`Timesheet`) differs only by its two hidden rows, which libmwaw
  sends without a height.

Model: `Spreadsheet.column_widths` (points, 256 or empty), `Spreadsheet.row_heights`
(`(row, height)` pairs), `Spreadsheet::column_width`, `row_height` (with the defaults). The
PDF/HTML table uses them for spreadsheet documents and leaves hidden rows out: when a sheet
stores widths or a height list, every row takes its height (listed, else 14 points), so
fills and grid lines follow the same rows.

## Print settings

What a generation 4–5 spreadsheet prints (`table/sheet_print.rs`, `Spreadsheet::print`,
ADR 0042). Offsets from the spreadsheet `DSET` tag:

| Offset | Size | Field |
|---|---|---|
| 24 | 2 + 2 | document size: rows, columns (Format > Document; 500 × 40 for a new sheet) |
| 32 | 4 × 2 | print range: top row, left column, bottom row, right column; all 0 = none |
| 60 | 2 + 2 | default column width, default row height (points) |
| 364 | 1 each | display flags: cell grid, (not seen set), column headings, row headings |
| 380 (v4), 384 (v5) | 2 + 2 | column heading height, row heading width (points) |

Sources: libmwaw dumps these bytes undecoded (`SpreadsheetDef`, `SpreadsheetDef-A`); the
meanings come from corpus experiments against AppleWorks 6's prints of the 50 public
spreadsheets (emulator, ADR 0031):

- Row headings are printed in exactly the 27 documents whose byte 367 is 1 (column letters in
  the 28 with byte 366 = 1: one prints columns only); the 5 with byte 364 = 1 print the dotted
  cell grid, the other 45 none. Heading sizes: 14 × 30 points in most, 32 wide for 3-digit
  row numbers, as the bytes say.
- The print range: Personal Finance Statement stores rows 15–126, columns A–I and prints them
  from row 15; a range of a single cell (two files) is the cursor: those print the whole
  sheet. Without a range AppleWorks prints from A1 to the cell table's last row and column
  (`CTAB` header), within the document size (Checkbook Balancer: 53 × 9, empty bordered rows
  included, 4 pages).
- Default row height: 16 in Checkbook Balancer (its 16-point unlisted rows land exactly where
  the PostScript clips them), 14 in most; 9 public files store another value than 14.
- After the row-height list come three more lists and then the row page breaks (2-byte
  records, rising row numbers): Home Inventory (13 breaks, 28 pages = 2 bands × 14), Weekly
  Planner (6) and Income Statement (1) start a page at exactly these rows. Column breaks are
  not in the corpus.
- Generations 1–3 and 6: not read (no printed spreadsheet in the corpus to confirm).

Cell borders: `CELL` byte 13, bits left 1, top 2, right 4, bottom 8 (`CellFormat::borders`);
Break-Even Analysis's row 12 (top on every cell, left on A, right on O) and its ruled total
rows print hairlines on exactly those sides. 43 public spreadsheets have bordered cells.

How AppleWorks lays the printed sheet out (PostScript of the same prints): the column heading
band on top and the row heading band left, both grey, each heading cell a raised button (1-point
white top and left edges, 0.533 grey bottom and right edges, black 1-point lines between the
cells); cells from the text area's corner plus the headings, below the header and above the
footer, which print inside the text area as in word processing (`Event Budget`: an 80-point
header, the cells from 72 + 80); text on the row's bottom (baseline = bottom − font descent);
pages across first (page 2 = the next columns of the same rows); a row starts a new page when
it would end past the text area's bottom less 1 point (the cells start 1 point inside it:
`JIAN Invoice`'s page 1 ends 719 points down a 720-point area); without a print range the sheet
prints to its last stored cell (blank formatted cells count) within the document size, not to
the cell table's recorded extent (`Fin Ratio Analysis` records row 128 and prints rows 1–66);
drawn objects (charts, text boxes) print on the page whose part of the sheet holds them, and
the print area reaches as far as they do (Mortgage Analyzer: 2 pages, the help box and chart on
page 2; `Event Budget`'s chart 431 points below A1 prints on page 2 under the rows page 1 did
not hold); with a print range they are placed from its first cell and left out when their
centre lies outside it (`Weekly Planner`: range from row 5, its title box does not print).
Spilling text is drawn once per cell it covers, each clipped to that cell: it stops at the
page's last column and goes on over the next band's first columns on the following page
(`Sales and Marketing Budget`). Cell borders and the frame around the printed area are
hairlines (`.008 lw`); a text box prints its border, and its fill only when the fill is
solid white and the box has a border (ADR 0075: `Gradebook`'s `1 G 53 130 303 378 rF` covers
the grid; 12 of 12 such public boxes, 0 of 57 with fill pattern 1, 0 of 11 coloured, 7 of 15
white ones without a border); text a chain of linked boxes cannot hold is not printed.
Left-aligned cell text starts 3 points right of the cell's left edge, right-aligned text ends
2 points left of its right edge (`Sales and Marketing Budget`: `397 399 :M (18040)S`, 25
points of digits ending at 422 in the cell 342–424; ADR 0075).

The heading drawing point by point (ADR 0070; `Cashflow Statement`, `Launch Schedule`,
`Gradebook`, every public print with headings the same), with `o` the text area's corner,
`w` × `h` the stored heading sizes and the cells' inside starting at `o + (w + 1, h + 1)`
(a point further in than the cell borders, which sit on `o + (w, h)`): the corner fill at
`o + (2, 1)`, `w − 1` × `h`; the column band from `o.x + w`, `o.y + 1`, `h` high; the row
band from `o.x + 2`, `o.y + h`, `w − 1` wide. Each heading cell's inside gets 1-point lines
(QuickDraw's pen hangs right of and below its coordinates): white along its top and left,
0.533 grey along its bottom (from one point in) and right, then the black 1-point line just
past its far edge. After the column labels a black line runs along the band's top (`o.y +
1` to `+ 2`, over the white tops), after the row labels one along the row band's outer left
(`o.x + 1` to `+ 2`); the hairline frame (`.016 lw`) is the rectangle from `o + 0.5`, `w +`
the columns' width by `h +` the rows' height. Labels are laid out in the 9-point Geneva bold
AppleWorks shows them in (digits 7 points wide, `A`, `M`, `W` 8, `I` 4, other letters 6),
centred in the cell rounding down, with the baseline 4 points above the cell's bottom
edge; LaserWriter prints them in Helvetica-Bold 9.36 and spreads a number of `n` digits so
its last glyph ends at that width (`3.589(10)A`, `2.692(100)A`: 5,577 row and 1,030 column
labels in the public prints).

Printed numbers (`Cell::shown_text`, PDF/HTML/Markdown; CSV unchanged): a general-format
number takes thousands separators when its format asks (`3,350`, Break-Even Analysis); dates
print as `8/2/01`, `Jul 7, 1997`, `July 7, 1997`, `Mon, Jul 7, 1997`, `Monday, July 7, 1997`
(codes 5–9; 5, 6 and 9 seen in the prints, 7 and 8 follow the same pattern). Times print
without a leading zero on the hour (380 printed times in the public prints, none padded), and
codes 10 and 11, which libmwaw does not name, are 12-hour times: `Weekly Planner` prints its
code 10 cells `7:00 AM`, `12:00 PM`, `6:00 PM` and its code 12 cells `7:30`, `12:30`, `1:00`.

### Spreadsheet frames in other documents

A spreadsheet zone shown by a frame in a drawing, word-processing or spreadsheet document
(zone number other than 1, `graphics.md` "Frames") prints the part of the sheet the frame
holds with the same settings: from A1 (or below the rows of the frame before it that shows
the same sheet), stored widths and heights, the default row height, cell styles, formats,
borders and the grid flag; the print range and page breaks do not apply. Emulator prints:
`Car For Sale Sign` (A1:B6, 258 + 390 points wide, six 65-point rows, blue label column,
dotted grid), `Business Plan` (four tables with ruled totals), `Annual Report`, `Memo 1`,
`Olympic Project` (one table in two frames). ADR 0045.

## Cell styles and fills

The style id of a generation 4–6 cell is a lookup id into the named styles (`styles.md`):
lookup → style definition → its graphic style id (+22) → the `GRPH` record, whose fill
colour and pattern paint the cell's background (libmwaw `ClarisWksDbaseContent::readRecordSS`,
`ClarisWksStyleManager::readGraphStyles`; private set: the 5 coloured spreadsheets resolve
every stored cell, 16–23 graphic styles each). `Cell::style`, `Document::cell_fill(style)`.
The same lookup gives the cell's format (`CELL`) and font (`CHAR`) above; the PDF/HTML table
paints the fill under the grid.

## Extended numbers

The IEEE 754 80-bit extended type of SANE: sign bit, 15-bit exponent (bias 16383), 64-bit
mantissa with an explicit integer bit. The model keeps the 10 bytes and the nearest `f64`;
infinities, NaNs and unnormal encodings are not numbers (`CellValue::Unknown`).

## Formulas

Tokens form a prefix expression, operator first (OFV, libmwaw `readFormula`; corpus: all 6 003
spreadsheet formulas decode completely).

| Token | Meaning | Operands |
|---|---|---|
| 00–05 | `<` `>` `=` `<=` `>=` `<>` | two expressions |
| 06 | `&` concatenation | two |
| 07–0B | `+` `-` `*` `/` `^` | two |
| 0C | percent (postfix) | one |
| 0D | negation | one |
| 0E | parentheses | one |
| 10 | 16-bit integer | |
| 11 | 32-bit integer | |
| 12 | 80-bit number | |
| 13 | cell reference: row word, column word | |
| 14 | range: two references | |
| 15 | text: length byte, bytes | |
| 16 | function: id byte, argument count byte, arguments | |
| 18 | 8-bit integer | |
| 19 | database field: index byte | |
| 1F | end of formula | |

A reference word with the high bit set is a signed 15-bit displacement from the formula's own
cell (shown without `$`); otherwise an absolute index (OFV). AppleWorks 6 stores two more bytes
per reference (libmwaw `readCellInFormula`; not in the corpus). Function ids follow libmwaw's
table (`ClarisWksDbaseContent::readFormula`; `1E` = `INT`, `49` = `SUM`, `1C` = `IF`); the
parser writes them with ClarisWorks' own names and `,` separators.

## Database fields

The field directory is a list zone (libmwaw `ClarisWksStruct::readHeader`): length (4), count
(2), two words, record size (2), extra header size (2), a word, then the records. The record
size is 118 in generation 1, 168 in generation 2 (OFV) and 172 in generation 5 (corpus: 32 files).

| Record offset | Meaning | Source |
|---|---|---|
| 0 | Pascal name, at most 63 bytes | OFV |
| 64 | field kind | OFV, libmwaw `readFields` |
| 70 | result kind of a calculation: 1 number, 2 date, 3 time | libmwaw |
| 117 | 16-bit flags; 0x80 = value list (generation 2+) | libmwaw |
| 121 | default kind (generation 2+) | libmwaw |

Kinds: 0 text, 1 number, 2 date, 3 time in every generation; 4 calculation and 5 summary in
generations 1–2 (OFV); from generation 4 on 4 pop-up menu, 5 checkbox, 6 radio buttons,
7 multimedia (generation 5) or calculation (generation 4), 10 calculation, 11 summary
(libmwaw; corpus: generation 5 files confirm 4, 5, 10, 11 by their content).

After the directory, each field owns 0–2 length-prefixed blocks: default text, choices (Pascal
strings) or the formula (first byte = token length) (libmwaw `readDefaults`; OFV "a following
length-prefixed definition"). The parser decodes formulas and choices and stops at the first
block that does not validate.

## Database values

Each table column is a field, each table row a record (libmwaw; corpus: records match
`mwaw2csv` row for row in every database document libmwaw converts).

Generations 4–6 prefix a size word. Then a flag word: high bit = an 80-bit number follows
(OFV); otherwise the low 12 bits are the text length and the top nibble is 0 (plain text,
padded to even), 2 (text followed by style runs) or 4 (generation 1 only, corpus: 2 values).
Dates are days since 1904-01-01 (OFV), times the fraction of a day, checkboxes 0/1, pop-up
menus and radio buttons the 1-based choice. Generations 1–4 store dates and times as an
*unnormal* 80-bit number: exponent `0x402d`, the integer bit clear, so the 64-bit mantissa is
the value times 2^17 (`00 00 00 01 1d 5a 00 00` is day 36525, 1 January 2004; `…40 00` is
0.125, 3:00). The flag word before it has the high bit and other bits that vary (`0x8010`,
`0x9fff`, `0x96e8`). SANE reads an unnormal number at its plain value, and so does the parser
(`table/extended.rs`). Evidence: LibreOffice's `ClarisWorks_DB_2.0` (generation byte 1) and
`_DB_4.0` give the dates and times their own notes list and the generation 5 and 6 copies of
the same database store as normal numbers (36525, 36555, 67906; 0.125, 0.1667, 0.2083);
libmwaw prints the same. The two other generation 4 times, which the note gives as 3:00 and
4:00, are ten zero bytes after the flag word `0x91c0` (both records alike), so they print
`00:00:00`, as libmwaw's do (L19). A number's flag word may also have the high
nibble 0xC or 0xD (corpus: 0xC07E, 0xC162, 0xC461, 0xC610, 0xDF00): still an 80-bit number,
which libmwaw leaves empty (L6). Plain text spells checkboxes `true`/`false` as libmwaw's text
does, CSV `TRUE`/`FALSE`; multimedia values (picture ids) are left out of text and CSV
([table-parity.md](../learnings/table-parity.md)).

The record list after the layouts (`database.md`) fixes the shown record order and the
found set; `Database::records` keeps table-row order, which is what libmwaw exports (CSV),
and `Database::record_order` the list.

## Database layouts

AppleWorks prints a database in its current layout, not as a table. The layout lists after
the cell table, the current layout, the record list (print order and found set) and the
field objects are in [`database.md`](database.md) (ADR 0044).
