# How it works

## Pipeline

```text
bytes ─> parse_header ─────────────> Header { generation, kind }
   │
   └──> find every "DSET" tag ──> parse_text_frame (validate, else skip)
                                        │
                                        ├─ read_blocks: paragraph runs, char runs, tokens,
                                        │               descriptors, chunks
                                        ├─ parse_runs ─> Vec<CharRun>
                                        └─ join chunks, drop final NUL ─> TextFrame.text (raw bytes)

   └──> every 32-bit length followed by PICT data ──> parse_picture (validate, else skip)
                                        └─ Picture { kind: Embedded | Preview, version, frame, data }

   └──> every "CTAB" tag ──> parse_cell_table: COLM per column, CHNK per 64 rows (validate, else skip)
                                        ├─ owner = last spreadsheet/database DSET before it
                                        ├─ spreadsheet: parse_sheet_cell ─> Cell { row, column, value }
                                        │     formula tokens ─> Expr ─> "=A1+B2" text, saved result kept
                                        └─ database: field directory after the DSET, field blocks,
                                              parse_db_value per cell ─> records[row][field]

Document { header, text_frames, pictures, spreadsheets, databases }
                                           ─> plain_text(encoding)   (body frame, CR → newline;
                                                                      tables as tab-separated rows)
                                           ─> cwk table: CSV (database header = field names)
                                           ─> cwk images: PNG via oxideav-pict, else .pct
                                 ─> serde JSON               (cwk json, parseToJson)
```

- `byte_reader.rs`: every read is bounds-checked and returns `Option`; the parser cannot panic
  on truncated or hostile input (tested by truncating fixtures at every length).
- Text stays as raw bytes in the model; decoding happens on output with a caller-chosen
  `Encoding` (ADR 0007).
- Frames are found by scanning, not by walking the zone list (ADR 0005). File order is kept.

## Verification loop

```text
make corpus  ─> corpus/files/<source>/<file>          (349 public sample files)
make oracle  ─> corpus/oracle/<source>/<file>.txt     (libmwaw mwaw2text)
make image-oracle ─> corpus/oracle-images/            (pictures libmwaw's debug build dumps)
tools/corpus/make_csv_oracle.py ─> corpus/oracle-csv/  (libmwaw mwaw2csv for tables)
make differential ─> reports/differential.md          (verdict per file, per kind)
                  ─> reports/images.md                (pictures: both / only libmwaw / only us)
                  ─> reports/tables.md                (cwk table CSV vs mwaw2csv, cell by cell)
make coverage     ─> reports/coverage.md              (what libmwaw itself explains)
```

`make coverage` needs the full-debug libmwaw (`scripts/build-libmwaw-debug.sh`). Its `mwaw2raw`
writes `main-1.ascii`: one line per structure with offset, decoded fields and hex. Fields
libmwaw only names generically (`f0=`, `g1=`, `unkn=`, `dim?=`, `###`) are counted per zone
type: that ranking is the to-do list for reverse engineering.

## Data formats

- `cwk json` / `parseToJson`: `{ header: { generation, generation_byte, kind }, text_frames:
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size } ] } ] }`.
  `text` is a byte array on purpose (no lossy decoding). `spreadsheets: [ { zone_id, cells:
  [ { row, column, value } ] } ]` and `databases: [ { zone_id, fields: [ { name, kind, .. } ],
  records } ]`; values are tagged (`Number { value, raw }`, `Text`, `Formula { tokens, expr,
  text, cached }`, `Blank`, ..).
- Oracle CSV: libmwaw's `mwaw2csv` output; its header line is `Col1..N`, not field names.
- Oracle files: libmwaw's UTF-8 text, one file per corpus file.

## Troubleshooting

- `cwk text` prints nothing: the document has no body frame (letterheads, drawings). `cwk info`
  lists the frames that were found; `cwk json` shows their text.
- Garbled accents: try `--encoding windows-1252` (Windows files) or `shift-jis` (Japanese).
- Differential run fails with "no corpus": run `make corpus oracle` (needs `mwaw2text`, Debian
  package `libmwaw-tools`).

## Limits (v0.1)

- Text boxes, headers and footers are found but not placed: `plain_text` returns only the body.
- Painting bitmaps and embedded EPS are not extracted yet; 7 corpus pictures do not decode to
  PNG (written as `.pct`).
- Tokens (footnotes, mail-merge fields, page numbers), paragraph rulers, font names, styles,
  graphics and charts are not decoded yet (see roadmap).
- Spreadsheet cell formats (currency, date, time display) are not applied: such cells show
  as numbers. Formulas are decoded but not evaluated; the saved result is shown. Database
  layouts, summaries and the stored record order are not used.
