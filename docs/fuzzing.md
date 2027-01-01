# Fuzzing

Two layers (ADR 0015):

- `make check` runs `crates/clarisworks/tests/mutation_test.rs` on stable Rust: 2000 seeded
  mutations of a synthetic document holding a text frame, two PICTs, a bitmap, an EPS program
  and a preview, 2000 of a synthetic clip-art library, plus 8 mutations each of four corpus
  files when `corpus/` is present. Every
  parsed model is also exercised (`plain_text`, picture sizes, `to_rgba`, `bounding_box`).
- `make fuzz` runs the cargo-fuzz target `parse` (`fuzz/fuzz_targets/parse.rs`) for
  `FUZZ_SECONDS` (default 300). Needs nightly and cargo-fuzz:

```sh
rustup toolchain install nightly --profile minimal
cargo install cargo-fuzz
make fuzz FUZZ_SECONDS=600
```

Seed it with corpus files: copy some into `fuzz/corpus/parse/` (ignored by git). Crashes are
written to `fuzz/artifacts/parse/`; reproduce with
`cd fuzz && cargo +nightly fuzz run parse artifacts/parse/<file>`. Each one gets a regression
test in `crates/clarisworks/tests/fuzz_regression_test.rs`, rebuilt with the synthetic
builders (the fuzzer's inputs derive from third-party files and are not committed).

A second target, `office` (`fuzz/fuzz_targets/office.rs`, ADR 0078), parses under the
default limits and writes every document as DOCX and its tables as XLSX:
`cd fuzz && cargo +nightly fuzz run office`. It is slower per input (each export lays the
document out and may rasterise items); a 180 s run did 467 inputs without a crash.

## Run log

Options for both: `-max_total_time=300 -max_len=131072 -rss_limit_mb=2048 -timeout=10`,
seeded with 301 corpus files under 100 KB plus three files with bitmaps and EPS.

| Date | Duration | Result | Follow-up |
|---|---|---|---|
| 2026-12-29 | stopped early | out-of-memory: `malloc(4211081226)` in `parse_text_frame` | a mutated text-zone character count (~4 GB) sized the text buffer before the chunks were checked; now the buffer is sized from the chunks read. Regression: `a_huge_character_count_does_not_reserve_memory` |
| 2026-12-29 | 300 s | clean: 18 458 runs, no crash, no leak, no timeout | — |
| 2026-12-31 | 300 s | clean: 4 074 runs seeded with the 54 public clip-art libraries and the builder library; the target now also lays out a library's contact sheet (ADR 0073) | — |
| 2027-01-01 | 180 s each | clean: `office` 467 runs and `parse` 6 527 runs seeded with the public corpus; one slow unit for `office` (a drawing whose export rasterises items: 0.6 s in a release build, not a hang) | — |
