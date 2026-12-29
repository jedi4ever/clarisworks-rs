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

Document { header, text_frames } ─> plain_text(encoding)   (body frame, CR → newline)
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
make differential ─> reports/differential.md          (verdict per file, per kind)
make coverage     ─> reports/coverage.md              (what libmwaw itself explains)
```

`make coverage` needs the full-debug libmwaw (`scripts/build-libmwaw-debug.sh`). Its `mwaw2raw`
writes `main-1.ascii`: one line per structure with offset, decoded fields and hex. Fields
libmwaw only names generically (`f0=`, `g1=`, `unkn=`, `dim?=`, `###`) are counted per zone
type: that ranking is the to-do list for reverse engineering.

## Data formats

- `cwk json` / `parseToJson`: `{ header: { generation, generation_byte, kind }, text_frames:
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size } ] } ] }`.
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
- Tokens (footnotes, mail-merge fields, page numbers), paragraph rulers, font names, styles,
  spreadsheets, databases, graphics and charts are not decoded yet (see roadmap).
