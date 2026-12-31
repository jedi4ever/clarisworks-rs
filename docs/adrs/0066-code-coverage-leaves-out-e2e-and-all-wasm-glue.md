# 0066. Code coverage leaves out the browser-test crate and all wasm-bindgen glue

Status: accepted (2026-12-31)

## Context

ADR 0054 measures the default test suite per crate and leaves out what that suite does not
exercise by design: test code, the `#[wasm_bindgen]` glue (`clarisworks-wasm/src/lib.rs`,
`viewer_bindings.rs`, run under Node by `make wasm-smoke`) and the `differential` tool.
Two later additions fell outside that list without a decision:

- `crates/e2e` (ADR 0053): its WebDriver tests skip unless `CWK_E2E=1`, so the default
  suite runs only the harness's own unit tests and the report showed it at 55 % of lines.
  It was not in the baseline, so not gated, but `make code-coverage-bless` writes every
  measured crate and would have made that meaningless number a gate.
- `clarisworks-wasm/src/viewer_page_bindings.rs` (ADR 0060): the `pageCount`, `pageSvg`
  and `documentInfo` glue on `ViewerDocument`, three one-line forwards, split out of
  `viewer_bindings.rs` to keep files short. Being counted, its nine lines made the wasm crate
  fall below its baseline (93.49 % < 94.22 %) on every merge since the viewer grid.

## Decision

1. `make code-coverage` runs `cargo llvm-cov --workspace --exclude differential --exclude
   e2e`: the browser tests are measured by running them (`make e2e`), not by line counts of a
   suite that skips them.
2. The ignore pattern covers every glue file of `clarisworks-wasm`: `lib.rs`,
   `viewer_bindings.rs` and `viewer_page_bindings.rs`. The logic behind them
   (`viewer/`) stays measured, and `tools/wasm/smoke.cjs` now calls the three page exports
   too, so the glue is exercised where it runs.
3. A new glue file of `clarisworks-wasm` joins the ignore pattern in the same change; any
   other new crate is measured unless an ADR leaves it out.

## Consequences

- The wasm crate's numbers count only native-testable code (283 lines, all covered after
  this change's tests); the baseline was re-blessed upward, never lowered.
- The coverage report no longer lists `e2e`.
- The restoring change also added behaviour tests for what the ADR 0060-0062 merges left
  uncovered (`docs/testing.md`, "Code coverage").
