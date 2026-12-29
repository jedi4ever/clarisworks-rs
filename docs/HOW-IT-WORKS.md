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

Document { header, text_frames, pictures } ─> plain_text(encoding)   (body frame, CR → newline)
                                           ─> cwk images: PNG via oxideav-pict, else .pct
                                 ─> serde JSON               (cwk json, parseToJson)
                                 ─> clarisworks-pdf          (cwk pdf, renderPdf)
```

PDF (`crates/clarisworks-pdf`, [specs/pdf-rendering.md](specs/pdf-rendering.md)):

```text
Document ─> reading_order ─> FlowDoc (paragraphs, media, notes, warnings)
         ─> layout: line breaking + pagination, plus hooks (frames, tables, bitmaps,
            header/footer) ─> RenderPage { size, items }
         ─> pdf_writer (krilla, subset Liberation fonts) ─> PDF bytes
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
make differential ─> reports/differential.md          (verdict per file, per kind)
                  ─> reports/images.md                (pictures: both / only libmwaw / only us)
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
- `cwk pdf` prints `warning: picture N ... could not be decoded`: the PICT uses an opcode
  `oxideav-pict` rejects; the PDF shows a grey frame there. `cwk images --format pict` keeps
  the original.
- Differential run fails with "no corpus": run `make corpus oracle` (needs `mwaw2text`, Debian
  package `libmwaw-tools`).

## Limits (v0.1)

- Text boxes, headers and footers are found but not placed: `plain_text` returns only the body.
- Painting bitmaps and embedded EPS are not extracted yet; 7 corpus pictures do not decode to
  PNG (written as `.pct`).
- PDF pages are US Letter with one-inch margins, left-aligned serif text and no text boxes
  until page setup, rulers, font names and frame placement are wired into
  `clarisworks-pdf/src/build/hooks.rs`. CJK text is drawn as boxes (no CJK font bundled).
- Tokens (footnotes, mail-merge fields, page numbers), paragraph rulers, font names, styles,
  spreadsheets, databases, graphics and charts are not decoded yet (see roadmap).
