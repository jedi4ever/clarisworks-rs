# 0036. SDK documentation: every public item documented, guide examples compiled

Status: accepted (2026-12-29)

## Context

The crates were usable as a library and from JavaScript, but the only documentation was a
README snippet and a few lines of crate docs whose examples were never run. `cargo doc`
showed about 390 public items of `clarisworks` and `clarisworks-render` (struct fields, enum
variants, small methods) with no text at all, and nothing kept a written guide in step with
the API: a renamed method would leave stale examples behind, as happened in the README before.

## Decision

1. **`#![warn(missing_docs)]`** in `clarisworks`, `clarisworks-render` and `clarisworks-wasm`
   (the workspace lint table is shared with the CLI and tools, which have no public API).
   Clippy and rustdoc run with warnings as errors, so an undocumented public item fails
   `make check`. `make doc` (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace`,
   about 8 s after a source change, 2 s with none) is part of `make check` and also rejects broken or private
   intra-doc links.
2. **The guide's examples are doctests.** `docs/library.md` is included as the documentation
   of a `#[cfg(doctest)]` item in `clarisworks-render` (`LibraryGuideExamples`), the approach
   the rustdoc book recommends for external Markdown. `cargo test` compiles every Rust block;
   they are `no_run` because they read the reader's files. No extraction script, no
   `skeptic`-style build step.
3. **Crate-level examples run for real** against `crates/clarisworks/tests/fixtures/hello.cwk`,
   a 642-byte AppleWorks 6 document built by the synthetic test builder. `fixture_test.rs`
   rebuilds it and fails when the committed bytes drift (`CWK_BLESS_FIXTURES=1` rewrites it),
   so the fixture is ours, reproducible, and no third-party file enters git (ADR 0004).
4. **The JavaScript guide is checked by a test**: `javascript_doc_test.rs` reads the
   bindings and fails when an exported function, method or getter is missing from
   `docs/javascript.md`. JavaScript snippets are not executed (`make wasm-smoke` exercises the
   exports themselves).

Field docs say what the value is and its unit; they do not restate the type. Large files were
split to stay under 200 lines (types moved to `table/expr.rs`, `graphics/wrap_and_fill.rs`,
`style/margins.rs`, `shape_model.rs`, `alignment.rs`, `markdown_writer/destination.rs`),
re-exported from their old modules so every public path still resolves.

## Consequences

Every new public item needs a doc comment before the commit passes; new exports need a line in
`docs/javascript.md`. Guide examples break the build when the API changes, which is the point.
`no_run` examples prove the code compiles, not what it prints; the fixture-backed crate
examples assert output. Rejected: a `docs/library.md` extractor test (more code than the
`include_str!` item), `#![deny(missing_docs)]` in source (warn plus `-D warnings` gives the
same gate and keeps local `cargo build` usable while writing), and documenting the CLI's
internal modules (binary crate, no public API).
