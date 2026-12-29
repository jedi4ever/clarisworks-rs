# 0011. Spreadsheet cells keep raw bytes, a decoded formula and the saved result

Status: accepted (2026-12-29)

## Context

ClarisWorks stores spreadsheet cells in a cell table (`CTAB` / `COLM` / `CHNK`, see
`docs/format/tables.md`). Numbers are 80-bit extended floats, which Rust has no type for.
Formulas are token strings whose saved result is stored next to them. libmwaw's CSV export
prints the saved results; it recomputes nothing.

## Decision

- `Spreadsheet { zone_id, cells: Vec<Cell>, .. }`, one per spreadsheet `DSET` zone, in
  `Document.spreadsheets`; cells sorted by row then column, zero-based.
- `CellValue::Number { value: f64, raw }` keeps the stored bytes (2/4-byte integer or the 10
  extended bytes) beside the nearest `f64`; the conversion is our own, no crate.
- `CellValue::Formula { tokens, expr, text, cached }`: the raw tokens always; the decoded
  expression and its `=A1+B2` text only when every token is understood (never a partial
  guess); the saved result as a boxed value. The parser does not evaluate formulas.
- Exports (`to_csv`, `to_text`) show the saved result, like ClarisWorks and libmwaw.
- A cell whose kind is unknown is kept as `CellValue::Unknown { kind, raw }`; a cell whose
  header does not validate is left out.

## Consequences

CSV numbers are exact (`f64` shortest form) where libmwaw prints `%g`; the differential
compares numbers numerically. Cell formats (currency, date, time display) live in the style
table and are not applied yet; dates and times in spreadsheets show as numbers.
