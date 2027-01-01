# Word and Excel export

`cwk docx` writes a Word document, `cwk xlsx` an Excel workbook of the spreadsheets and
databases. Both are in the library crate `clarisworks-office`, the web viewer and desktop app
(PDF tab), and `cwk serve` (PDF tab). Decisions and evidence: [ADR 0078](adrs/0078-word-and-excel-export.md).

```sh
cwk docx letter.cwk                 # letter.docx
cwk xlsx --out budget.xlsx budget.cws
CWK_NOW=2026-01-01 cwk docx a.cwk   # reproducible bytes (date fields, creation time)
```

```rust,no_run
use clarisworks_office::{OfficeExt, OfficeOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = clarisworks::open("budget.cws")?;
    std::fs::write("budget.docx", doc.to_docx()?)?;
    let (xlsx, report) = clarisworks_office::xlsx(&doc, &OfficeOptions::default())?;
    std::fs::write("budget.xlsx", xlsx)?;
    println!("{} of {} formulas stay formulas", report.formulas_translated, report.formulas);
    Ok(())
}
```

## What goes where

| Document | DOCX | XLSX |
|---|---|---|
| Word processing (main text flows) | a flowing Word document: paragraphs in reading order with their rulers, styles, sections and columns, header and footer with page-number fields, footnotes, page breaks, inline pictures; frames, pictures and shapes placed on a page anchored at their page positions | its spreadsheet frames, if any |
| Word processing laid out in frames, drawings, presentations, spreadsheets, paintings, clip-art libraries | one Word section per page of our layout (same page size and page breaks), every item at its page position: text as text boxes, pictures as anchored pictures, plain shapes as Word shapes, cell grids as floating tables, everything Word cannot draw (gradients, patterns, turned or mirrored items) as a picture of itself | spreadsheets: the document's own sheet, then each spreadsheet frame |
| Database | one table: the field names as a header row repeated on every page, one row per record with the values `cwk csv` writes | one sheet: field names as the first row (bold), one row per record with typed values |

Presentations come out one section per slide, libraries as their contact sheet (the gallery
the PDF prints), so the DOCX shows the same pages as `cwk pdf`.

### DOCX mapping

- **Character styles**: font family as the metric-compatible standard face our PDF draws
  with (Times New Roman, Arial, Courier New for the bundled Liberation families; other names
  kept when the font is not replaced), size, bold, italic, underline, double underline,
  strike-through, outline, shadow, colour, condensed/extended spacing, super/subscript as an
  exact rise and size.
- **Paragraphs**: alignment, left/right/first-line (hanging) indents, space before and after,
  line spacing (points → exact; multiples → Word's auto multiple), tab stops (left, centre,
  right, decimal) with leaders (dots, hyphens, underscores), page breaks.
- **Page**: paper size, orientation, margins, header and footer distance, columns (count and
  gap).
- **Fields**: page number and page count as Word fields; date and time fields as their text
  at the conversion time (`CWK_NOW`), empty without a conversion time (library default).
- **Pictures**: PNG from our picture conversion (JPEG kept as JPEG), full resolution.
- **Header and footer**: the document's own (`DocInfo`), else the frame most pages of our
  layout print (the body's sections name them), a bare first page as Word's title page; a
  body flowed from the saved page layout places them where our PDF prints them.
- **Sheet cells on a page**: a floating table; text running over empty neighbour cells sits
  in its own cell merged with them (`w:gridSpan`), and text wider than its room runs out of
  the cell rather than wrapping; objects painted under the sheet go behind the text, where
  Word draws tables.
- **Properties**: title, subject (category), author, keywords, description, version; the
  creation time is the conversion time, omitted without one.

### XLSX mapping

- **Values**: numbers, text, logical values (`TRUE`/`FALSE`), errors (`#DIV/0!`, `#N/A`, …),
  dates and times as Excel serials (ClarisWorks counts days from 1904, Excel from 1900) with
  a date/time format.
- **Number formats**: General, fixed, currency, percent, scientific with their decimals and
  thousands separators; negative in parentheses; the date formats (short, medium, long, with
  weekday) and time formats (with or without seconds, 12/24 h).
- **Cell style**: font, size, bold/italic/underline, colour, horizontal alignment, wrap,
  borders, fill; column widths and row heights in points.
- **Formulas**: translated to Excel when every part has an exact Excel meaning (references,
  ranges, operators, literals and the functions Excel has with the same name and arguments;
  `CONCAT` → `CONCATENATE`, `COUNT2` → `COUNTA`), written with the saved result so Excel shows
  the same value before recalculating. Others (AppleWorks-only functions such as `DAYNAME`,
  `MONTHNAME`, `NUMTOTEXT`, `DAYOFYEAR`) keep the saved value; `cwk xlsx` prints how many.
- **Properties** as for the DOCX; the creation time is the conversion time, else 1980-01-01
  (rust_xlsxwriter would use the clock).

## Verification (`make office-compare`)

OnlyOffice is the visual oracle: its `x2t` converter, headless in a Docker image pinned by
digest and checksum (`tools/office/Dockerfile`, 561 MB), run with `--network none`, renders
each DOCX/XLSX to PDF. OnlyOffice is AGPL-3.0 and only run as a separate program: never
linked, vendored or shipped. No Microsoft cloud, LibreOffice or Google conversion.

```sh
make office-compare                                   # public corpus → reports/office
make office-compare OFFICE_GOLDENS=/tank/cwk/cwk-emu/goldens/public   # + AppleWorks prints
```

1. `tools/office/export_corpus.sh`: every file → our PDF, DOCX, XLSX (sheets and databases),
   `cwk text` and `cwk table` output.
2. `tools/office/score.sh`: OnlyOffice renders; the print scorer
   (`tools/emulator/compare_pages.py`) compares each render with our own PDF
   (`reference_pages.py` turns our PDF into the scorer's page images and words) and, with
   goldens, with AppleWorks's print (hard links to the goldens, never copies);
   `summary.py` prints per kind: documents, same page count, layout difference, words in
   place.
3. `tools/office/structural.py` (uv with python-docx and openpyxl): every file re-read, DOCX
   text against `cwk text`, main-sheet cells against `cwk table` with the reasons of every
   mismatch.
4. `tools/office/gallery.sh`: `reports/office/gallery/index.html`, one row per document,
   worst first: AppleWorks print | our PDF | OnlyOffice render of the DOCX | of the XLSX,
   at 100 dpi.
5. `tools/office/text_loss.sh` (`text_loss.py` in the `cwk-visual` image: poppler, Pillow)
   writes `loss.txt` and `loss.jsonl`: per document, the words of our PDF missing from the
   DOCX render, the words in the render's text that it does not draw (under a shape, cut off
   by a box), and on fixed pages the words moved more than 12 points; worst first, with
   totals. Run it after a change to text boxes, tables or
   anchoring: a lost letterhead or a hidden cell shows here before any score moves.

Numbers and the gate: ADR 0078. The gate is documentation only for now (no CI job): a
change to the office crate keeps every public file exporting, 0 re-read failures, and the
per-kind numbers no worse than the ADR's.
