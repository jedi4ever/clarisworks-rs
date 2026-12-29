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

   └──> "DSET" kind 0 with exact sizes ──> parse_graphics_zone ─> GraphicsZone { objects }
                                        ├─ object records: kind, bounds, style, zone links
                                        └─ data after the zone: polygon points, PICT offsets

Document { header, text_frames, pictures, graphics, page_setup }
   ├─ layout::ZoneGraph (links, roots, roles) ─> text_reading_order ─> plain_text(encoding)
   ├─ layout() ─> pages of placed objects (absolute points) ─> cwk svg
                                           ─> cwk images: PNG via oxideav-pict, else .pct
                                 ─> serde JSON               (cwk json, parseToJson)
```

- `byte_reader.rs`: every read is bounds-checked and returns `Option`; the parser cannot panic
  on truncated or hostile input (tested by truncating fixtures at every length).
- Text stays as raw bytes in the model; decoding happens on output with a caller-chosen
  `Encoding` (ADR 0007).
- Frames are found by scanning, not by walking the zone list (ADR 0005). File order is kept.
- Graphics zones are found the same way; the zone graph built from their links decides the
  reading order (libmwaw's send order, ADR 0014) and the page placement used by `cwk svg`.
  Every graph walk keeps a visited set, so cyclic zone links cannot loop.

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
- Differential run fails with "no corpus": run `make corpus oracle` (needs `mwaw2text`, Debian
  package `libmwaw-tools`).

## Limits (v0.1)

- `plain_text` copies libmwaw: text that libmwaw draws into generated pictures (groups of
  frames on one page) is left out; `layout()` still has it.
- `cwk svg` wraps text with an estimated glyph width and one font size per frame; painting
  bitmaps, spreadsheet and chart frames are placeholders.
- Painting bitmaps and embedded EPS are not extracted yet; 7 corpus pictures do not decode to
  PNG (written as `.pct`).
- Tokens (footnotes, mail-merge fields, page numbers), paragraph rulers, font names, styles,
  spreadsheets, databases and charts are not decoded yet (see roadmap).
