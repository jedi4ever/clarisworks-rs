# 0008. PICT decoding lives in the CLI, using oxideav-pict

Status: accepted (2026-12-29)

## Context

Users want the pictures inside documents as files they can open. ClarisWorks stores QuickDraw
PICT, which few modern tools read (ImageMagick fails on some of the same pictures). Writing a
QuickDraw rasteriser is a project of its own.

## Decision

The library only finds pictures and returns their raw PICT bytes (no new dependencies). The
CLI decodes them to PNG with [`oxideav-pict`](https://github.com/OxideAV/oxideav-pict) (MIT,
pure Rust, clean-room from Inside Macintosh, `default-features = false` so no framework
dependency), pinned to `=0.0.8` because 0.0.x releases may break. Pictures it cannot decode are
written as `.pct` files with the standard 512-byte header instead.

## Consequences

On the corpus: 182 pictures found, 175 written as PNG, 7 fall back to PICT (all with the same
decoder error on a `fontName` opcode, worth reporting upstream). The decoder is young
(2 stars); the fallback keeps every picture available. The WASM build stays small because it
does not decode pictures.
