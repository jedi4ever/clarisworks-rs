# How it works

## Pipeline

```text
bytes ─> parse_header ─────────────> Header { generation, kind }
   │
   └──> find every "DSET" tag ──> parse_text_frame (validate, else skip)
                                        │
                                        ├─ read_blocks: paragraph runs, char runs, tokens,
                                        │               descriptors, chunks
                                        ├─ parse_runs ─> Vec<CharRun> (invalid: kept empty)
                                        ├─ parse_tokens + field names ─> Vec<Token>
                                        └─ join chunks, drop final NUL ─> TextFrame.text (raw bytes)

   └──> other DSET zones ──> summarise_zone ─> ZoneSummary { kind, group objects }

   └──> every 32-bit length followed by PICT data ──> parse_picture (validate, else skip)
                                        └─ Picture { kind: Embedded | Preview, version, frame, data }
   └──> DSET zones of kind 4 ──> zone header, colour map, pixel block (depth from length)
                                        └─ Bitmap { width, height, bits_per_pixel, palette, pixels } ─> to_rgba
   └──> length + "%!PS-Adobe-… EPSF-" ──> PostScript { offset, data } ─> bounding_box

Document { header, text_frames, zones, pictures, bitmaps, postscript }
   ─> detect_encoding() ─> plain_text(encoding)   (body + footnotes, «fields», inline text boxes)
                                           ─> cwk images: PNG via oxideav-pict, else .pct;
                                              bitmaps as PNG, EPS as .eps
                                 ─> serde JSON               (cwk json, parseToJson)
```

- `byte_reader.rs`: every read is bounds-checked and returns `Option`; the parser cannot panic
  on truncated or hostile input (tested by truncating fixtures at every length).
- Text stays as raw bytes in the model; decoding happens on output with a caller-chosen
  `Encoding` (ADR 0007), by default the one `detect_encoding` guesses (ADR 0010).
- `plain_text` follows libmwaw's reading order: footnote `[n]` markers with the note after the
  paragraph, merge fields as `«name»`, and the text boxes of inline graphics that libmwaw
  does not draw as pictures (ADR 0009, `docs/format/text-tokens.md`).
- Frames are found by scanning, not by walking the zone list (ADR 0005). File order is kept.

## Verification loop

```text
make corpus  ─> corpus/files/<source>/<file>          (349 public sample files)
make oracle  ─> corpus/oracle/<source>/<file>.txt     (libmwaw mwaw2text)
make image-oracle ─> corpus/oracle-images/            (pictures libmwaw's debug build dumps)
make differential ─> reports/differential.md          (verdict per file, per kind)
                  ─> reports/images.md                (pictures: both / only libmwaw / only us)
                  ─> reports/encodings.md             (detected encodings vs reports/encodings-expected.txt)
make coverage     ─> reports/coverage.md              (what libmwaw itself explains)
```

`make coverage` needs the full-debug libmwaw (`scripts/build-libmwaw-debug.sh`). Its `mwaw2raw`
writes `main-1.ascii`: one line per structure with offset, decoded fields and hex. Fields
libmwaw only names generically (`f0=`, `g1=`, `unkn=`, `dim?=`, `###`) are counted per zone
type: that ranking is the to-do list for reverse engineering.

## Data formats

- `cwk json` / `parseToJson`: `{ header: { generation, generation_byte, kind }, text_frames:
  [ { offset, zone_id, position, text: [bytes], runs: [ { start, font_id, face, size } ],
  tokens: [ { position, kind, offset } ] } ], zones: [ { offset, zone_id, kind, objects } ],
  pictures: [ … ] }`.
  `text` is a byte array on purpose (no lossy decoding).
- Oracle files: libmwaw's UTF-8 text, one file per corpus file.

## Troubleshooting

- `cwk text` prints nothing: the document has no body frame (letterheads, drawings). `cwk info`
  lists the frames that were found; `cwk json` shows their text.
- Garbled accents: detection guessed wrong; force `--encoding mac-roman`, `windows-1252` or
  `shift-jis`.
- Differential run fails with "no corpus": run `make corpus oracle` (needs `mwaw2text`, Debian
  package `libmwaw-tools`).

## Limits (v0.2)

- Text boxes, headers and footers are found but not placed: `plain_text` returns only the body.
- 7 corpus pictures do not decode to PNG (an `oxideav-pict` bug, written as `.pct`); EPS is
  exported as-is, not rasterised.
- Robustness: `make check` runs a deterministic mutation test; `make fuzz` runs cargo-fuzz
  (nightly). See [fuzzing.md](fuzzing.md).
- Page-number, date and time fields print nothing (as in libmwaw's text output).
- Paragraph rulers, font names, styles, spreadsheets, databases, graphics (beyond the object
  list of groups) and charts are not decoded yet (see roadmap).
