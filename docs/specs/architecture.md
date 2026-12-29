# Architecture

## Crates

| Crate | Role | Depends on |
|---|---|---|
| `clarisworks` | parser library and model | `encoding_rs`, `serde` |
| `cwk-cli` | `cwk info|text|json|images` | `clarisworks`, `serde_json`, `oxideav-pict`, `png` |
| `clarisworks-wasm` | `parseToJson`, `plainText` for browsers | `clarisworks`, `wasm-bindgen` |
| `differential` | corpus comparison with libmwaw | `clarisworks` |

## Library modules

| Module | Responsibility |
|---|---|
| `byte_reader` | `ByteReader`: bounds-checked big-endian reads, tag search |
| `header` | `Header`, `Generation`, `DocumentKind`, `parse_header` |
| `text_frame` | `TextFrame`, `parse_text_frame`: validates one text `DSET` zone |
| `text_blocks` | length-prefixed blocks and chunk descriptors after a text zone |
| `char_run` | `CharRun`, `Face`, `parse_runs` |
| `token` | `Token`, `TokenKind`, `parse_tokens`: the token block and field names |
| `zone_summary` | `ZoneSummary`, `ZoneKind`, `GroupObject`: non-text zones, graphics-group objects |
| `frame_position` | `FramePosition` from the text-type nibble |
| `encoding` | `Encoding`: Mac Roman, Windows-1252, Shift-JIS |
| `encoding_detection` | `EncodingChoice`, `Document::detect_encoding` |
| `plain_text` | `Renderer`: text the way libmwaw's text output reads it (footnotes, fields, inline graphics) |
| `picture` | `Picture`, `PictureKind`, `Frame`, `find_pictures`: embedded PICT and the preview |
| `bitmap/` | `Bitmap`, `find_bitmaps`: bitmap zone header, colour map, pixel layout, `to_rgba` |
| `postscript` | `PostScript`, `find_postscript`: length-prefixed EPS programs |
| `document` | `Document`, `parse`: ties the pieces together |
| `error` | `ParseError` |

## Principles

- Parsing never panics; invalid structures are skipped (`Option` chains), only an unusable
  header is an error.
- The model keeps raw evidence (offsets, raw bytes) so later layers can re-interpret it.
- One module per format structure, each under 200 lines, each with its format note in
  `docs/format/`.
