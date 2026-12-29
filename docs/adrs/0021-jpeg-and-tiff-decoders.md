# 0021. QuickTime pictures: JPEG with zune-jpeg, TIFF with our own baseline decoder

Status: accepted (2026-12-29)

## Context

AppleWorks 6 stores pasted photos as QuickTime images: inside a PICT (`$8200` opcode, codecs
`'tiff'` and `'raw '` in the private test set) or as the `QTIM` record of a QuickTime picture
object (codecs `'JPG '` and `'PDF '`). `oxideav-pict` (ADR 0008) decodes only `'raw '` and
renders other codecs as a black canvas (upstream P3, P4). Before this decision 125 private
photos were black and 46 were not found at all (12 documents with a blank first page).

## Decision

- The parser (`clarisworks`, no new dependency) finds both forms and exposes them as
  `Picture::quicktime` (codec, size, payload range) with the raw bytes kept;
  `Limits::max_quicktime_pixels` caps the declared size.
- JPEG is decoded with [`zune-jpeg`](https://github.com/etemesi254/zune-image) `=0.5.19`
  (MIT OR Apache-2.0 OR Zlib, pure Rust, `default-features = false` + `std`), in
  `clarisworks-render` only. It is already in the tree through krilla's `raster-images`, so it
  adds no new crate to the build; pinned to the locked version. The PDF embeds the JPEG bytes
  as they are (krilla `Image::from_jpeg`, `DCTDecode`), the HTML writer as `data:image/jpeg`,
  `cwk images` writes `.jpg`; the RGBA pixels serve PNG and SVG.
- TIFF uses the baseline uncompressed decoder `pict/quicktime_tiff.rs` from the private-fixes
  branch (one IFD, 8-bit, no compression: all 125 private TIFFs), not the `tiff` crate: the
  crate would pull in `flate2`, `weezl` and `fax34` for compressions no file uses.
- A codec without a decoder is never handed to `oxideav-pict`: callers get `None`, draw a grey
  outline, warn, and `cwk images` keeps the stored data.

## Consequences

Private set: all 46 `'JPG '` and 125 `'tiff'` images decode; the 12 blank first pages show
their photos (visual score 910 → 914 of 1364, `page-1-blank` 12 → 0). `'PDF '` records (2
files) stay outlines. The WASM build is unchanged (decoders live outside the core crate).
Compressed TIFF or progressive/arithmetic JPEG variants not seen yet would need the `tiff`
crate or more `zune-jpeg` features; `make deny` covers any such addition.
