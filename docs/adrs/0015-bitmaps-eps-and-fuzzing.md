# 0015. Painting bitmaps, embedded EPS and fuzzing

Status: accepted (2026-12-29)

## Context

Pictures (ADR 0008) cover QuickDraw PICT only. Painting documents and paint frames store raw
pixels in bitmap zones (594 in the corpus); two stationery files embed EPS programs, one of
which libmwaw extracts, so the image differential could not reach zero misses. The parser had
only "truncate at every length" tests: nothing exercised random corruption.

## Decision

1. **Bitmaps in the core crate, PNG in the CLI.** `Document.bitmaps: Vec<Bitmap>` keeps the
   raw rows, depth, row stride and palette; `Bitmap::to_rgba()` expands them. The library stays
   dependency-free for wasm; `cwk images` encodes PNG with the `png` crate it already uses.
   The depth is inferred from the pixel block length plus the colour-map size, and the bitmap
   is skipped unless exactly one depth fits (never guess).
2. **EPS as its own list, not a `PictureKind`.** `Document.postscript: Vec<PostScript>` (raw
   program + `bounding_box()`). `Picture` means "QuickDraw PICT with a frame and version";
   folding EPS in would make every `Picture` consumer check the format. `cwk images` writes the
   program unchanged as `.eps`; rasterising PostScript is out of scope.
3. **Fuzzing in two layers.** `fuzz/` is a cargo-fuzz target (`parse`) in its own workspace,
   excluded from the root one, so stable builds and `make check` never need nightly; run it
   with `make fuzz`. It depends on `libfuzzer-sys =0.4.13` (MIT OR Apache-2.0, the standard
   cargo-fuzz binding, harness only). `make check` runs a stable deterministic mutation test
   (`tests/mutation_test.rs`: seeded xorshift byte flips, length-word overwrites, truncations
   and splices over synthetic fixtures and, when present, four corpus files) asserting no
   panic. Every crash the fuzzer finds gets a regression test in `tests/fuzz_regression_test.rs`.

## Consequences

- 594 bitmaps (1, 4, 8, 16 and 32 bits) and both EPS programs are exported; the image
  differential counts EPS as pictures and its baseline drops to 0 missed.
- Bitmap zones of version 1 files and depths that do not fit the length are skipped.
- The first fuzz run found an out-of-memory (text buffer reserved from an unchecked count);
  fixed. Fuzz runs are logged in `docs/fuzzing.md`.
- The 7 PICTs `oxideav-pict` cannot decode stay `.pct`; the cause is upstream
  (`docs/learnings/oxideav-pict-bug.md`).
