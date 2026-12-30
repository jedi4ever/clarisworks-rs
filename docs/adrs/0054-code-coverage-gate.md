# 0054. Code coverage measured per crate and gated against a baseline

Status: accepted (2026-12-30)

## Context

The test suite had no measure of how much of the code it runs. A first `cargo llvm-cov`
run of main (2ab4992) gave 95.6 % of the lines of `clarisworks` and 93.4 % of
`clarisworks-render`, with whole areas untested: the PDF writer's tables, images and text
faces, picture files kept as stored, Markdown media, chart variants, AppleWorks 6 table
rendering, formulas and damaged cell tables. Nothing stopped a change from adding untested
code. The full instrumented run takes about two minutes on 24 cores and several GB of disk,
too slow and too large for `make check` and the pre-commit hook. The maintainer's rule is
that CI runs nothing on branch pushes or pull requests.

## Decision

1. **Measure with cargo-llvm-cov, the default test suite and the public corpus.** `make
   code-coverage` runs unit and integration tests of the workspace, corpus tests included,
   minus test code (`*_test.rs`, `tests/`), the wasm-bindgen glue (run under Node by `make
   wasm-smoke`) and the `differential` tool.
2. **A line is covered when any test binary runs it.** `scripts/code_coverage.py` computes
   lines and regions per crate from the JSON export's merged segments (as `llvm-cov show`
   does), not from `--summary-only`, which counts a library's unit-test copy and its
   integration-test copy apart and so reports lines only unit tests run as missed.
3. **A committed baseline, not a fixed target.** `reports/code-coverage-baseline.txt` holds
   line and region percentages per crate; a run more than 0.1 points below fails. `make
   code-coverage-bless` rewrites it when tests are added. 99 % of lines is the aim for the
   libraries, not a gate: the remaining lines are mostly validation guards that well-formed
   structures cannot reach, and contorting the parser or the tests to reach them would make
   both worse.
4. **CI after a merge.** `.github/workflows/coverage.yml` runs the gate on pushes to main
   that touch the Rust code or the gate, and by hand; never on branch pushes or pull
   requests. It is not part of `make check`.
5. **Tests that assert.** New tests check decoded values, drawn pixels or written bytes,
   built from synthetic fixtures (`tests/support`) or public corpus files; a call without an
   assertion does not count as a test. `coverage(off)` is not used.

## Consequences

- Line coverage now: `clarisworks` 98.93 %, `clarisworks-render` 98.34 %, `cwk-cli` 91.47 %
  (`docs/testing.md` "Code coverage" lists before and after and what is left out).
- Coverage can no longer drop unnoticed after a merge; a branch learns of a drop by running
  `make code-coverage` itself, on a machine with disk to spare.
- The writing of these tests removed one function nothing called (`build::frame_block`)
  and found no wrong behaviour.
- The gate's numbers shift slightly with the compiler; the 0.1-point tolerance absorbs it,
  a larger shift needs a re-bless with a note in the commit.
