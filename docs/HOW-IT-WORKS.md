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

   └──> header area: DocHeader, print record (scan), DocInfo ──> PageSetup
   └──> end table ─> STYL zone lists (v4–6) / header ruler list + FNTM zone (v1–3)
                       ─> fonts, rulers, StyleSheet; paragraph runs get ruler_id

   └──> every 32-bit length followed by PICT data ──> parse_picture (validate, else skip)
                                        └─ Picture { kind: Embedded | Preview, version, frame, data }

Document { header, text_frames, pictures, page, fonts, rulers, styles } ─> plain_text(encoding)   (body frame, CR → newline)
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
make page-oracle  ─> corpus/oracle-pages/             (libmwaw's first page span, points)
make differential ─> reports/differential.md          (verdict per file, per kind)
                  ─> reports/images.md                (pictures: both / only libmwaw / only us)
                  ─> reports/pages.md                 (page size and margins, when the page oracle exists)
make coverage     ─> reports/coverage.md              (what libmwaw itself explains)
```

`make coverage` needs the full-debug libmwaw (`scripts/build-libmwaw-debug.sh`). Its `mwaw2raw`
writes `main-1.ascii`: one line per structure with offset, decoded fields and hex. Fields
libmwaw only names generically (`f0=`, `g1=`, `unkn=`, `dim?=`, `###`) are counted per zone
type: that ranking is the to-do list for reverse engineering.

## Data formats

- `cwk json` / `parseToJson`: `{ header: { generation, generation_byte, kind }, text_frames:
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size, color },
  … ], paragraphs: [ { start, style_ref, ruler_id } ] } ], pictures, page, fonts, rulers,
  styles }`. Distances are in points as stored (ADR 0013).
  `text` is a byte array on purpose (no lossy decoding).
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
- Page setup, font names, colours, paragraph rulers and named styles are decoded (ADR 0013);
  character styles (`CHAR`) and list levels are not.
- Tokens (footnotes, mail-merge fields, page numbers), spreadsheets, databases, graphics and charts are not decoded yet (see roadmap).
