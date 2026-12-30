# Testing

## Code coverage

How much of the Rust code the default test suite runs, per crate, measured with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and gated against a committed
baseline (ADR 0054). Not to be confused with `make coverage`, which reports which features
of the *file format* the corpus uses.

### Running it

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
make corpus           # the baseline counts the corpus-driven tests
make code-coverage    # about 2 minutes on 24 cores; fails when a crate drops
```

`make code-coverage` runs `cargo llvm-cov --workspace --exclude differential --json` (unit
and integration tests, the corpus tests included) into `target/code-coverage.json`, then
`scripts/code_coverage.py` prints lines and regions per crate and compares them with
`reports/code-coverage-baseline.txt`. A crate more than 0.1 points below its baseline fails
the run. After adding tests, `make code-coverage-bless` rewrites the baseline: commit it
with the tests. The instrumented build is several GB: run it on a machine with room, not
on a small dev box.

The script counts a line or region as covered when *any* test binary runs it. A library
is built twice for its tests (with its unit tests, and as a dependency of the integration
tests); llvm-cov's own `--summary-only` keeps the two copies apart and counts a line only
the unit tests run as missed, while `llvm-cov show` and `--show-missing-lines` merge them.
The script follows the merged view (LLVM's line rules on the export's per-file segments).
For the missed lines themselves:

```sh
cargo llvm-cov report --show-missing-lines --ignore-filename-regex '(_test\.rs|/tests/)'
```

It runs in CI after a merge to main (`.github/workflows/coverage.yml`), never on branch
pushes or pull requests, and is not part of `make check` (too slow).

### What is left out, and why

| Left out | Why |
|---|---|
| `*_test.rs`, `tests/` (test code and the `tests/support` builders) | Test code, not code under test. |
| `clarisworks-wasm/src/lib.rs`, `viewer_bindings.rs` | `#[wasm_bindgen]` glue: compiled for `wasm32` only in use, exercised by `make wasm-smoke` under Node, not by `cargo test`. The viewer logic behind it (`viewer/`) is measured. |
| `differential` | A comparison tool run by `make differential` against libmwaw; its own tests cover the pure parts. |

No `coverage(off)` attributes are used.

### Where it stands

| Crate | Lines before | Lines now | Regions before | Regions now |
|---|---|---|---|---|
| clarisworks | 95.64 % | 98.93 % | 91.02 % | 93.97 % |
| clarisworks-render | 93.42 % | 98.34 % | 92.58 % | 97.62 % |
| clarisworks-wasm (viewer) | 94.22 % | 94.22 % | 92.93 % | 92.93 % |
| cwk-cli | 91.47 % | 91.47 % | 87.32 % | 87.32 % |

"Before" is main at 2ab4992, measured the same way. What keeps the libraries from 99 %:

- **Defensive guards that valid structures never reach.** The parser checks every field it
  reads and drops what does not validate; many `?`/`return None` arms behind an earlier
  check cannot fire (for example a list whose size was already checked cannot then run out
  of bytes). They are counted as regions, which is why region coverage of `clarisworks`
  (94 %) trails its lines. Removing them would trade safety on hostile files for a number.
- **Layout fallbacks** (`clarisworks/src/layout/`): zones missing from the graph, nesting
  cycles and page fallbacks that only a damaged zone graph reaches. A synthetic graph that
  hits each needs most of a document; the fuzz targets reach them, the unit tests do not.
- **Renderer branches for rare inputs** (`build/inline_objects.rs`, `pdf_writer/pattern.rs`,
  `pict/mod.rs`): inline objects nested in table cells, patterns of zero size and picture
  codecs with no corpus example.
- `cwk-cli` is not a target: `serve` (a local web server), `md_export` and `table_export`
  are tested through the binary in `tests/`, and parts of them only with files the public
  corpus does not have.
