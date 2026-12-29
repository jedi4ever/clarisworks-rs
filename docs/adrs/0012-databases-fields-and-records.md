# 0012. Databases: field directory plus records from the cell table

Status: accepted (2026-12-29)

## Context

A ClarisWorks database stores its field directory after the database `DSET` zone and its
values in the same cell table as a spreadsheet, one table column per field and one row per
record. libmwaw's `mwaw2csv` loses the field names (it writes `Col1..N`).

## Decision

- `Database { fields: Vec<DatabaseField>, records: Vec<Vec<CellValue>>, record_rows, .. }`
  in `Document.databases`; `DatabaseField { name: Vec<u8>, kind: FieldKind, .. }` with the
  raw name bytes, the kind, and a decoded calculation formula (field references written by
  name) and choices when their blocks validate.
- Records are in cell-table row order (what libmwaw exports); every record has one value per
  field, `Blank` where nothing is stored. The stored record list (display order) is not used yet.
- `to_csv` writes the real field names as the header line, dates as `YYYY-MM-DD`, times as
  `HH:MM:SS`, checkboxes as `TRUE`/`FALSE` and pop-up/radio values as the choice text.
- A database without a valid field directory is skipped, not guessed.
- Untrusted counts are capped: at most 2^20 cells per table, and records × fields never more.

## Consequences

`cwk table` gives a usable CSV with headers. Summary fields and layouts (forms, reports) are
not interpreted.
