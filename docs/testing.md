# Testing

How this project knows it works, layer by layer, and how to run each. `make check` (also the
pre-commit hook) runs the first three; the others need extra data or a browser.

| Layer | What it checks | Run |
|---|---|---|
| Unit and integration tests | parser structures, every truncation never panics, renderers, CLI, `cwk serve` routes, wasm bindings' Rust side (synthetic files from `crates/clarisworks/tests/support/`) | `make test` |
| Page unit tests | the web viewer's JavaScript modules (URL parameters, sanitizer, keys, messages…) in Node | `make test-web` |
| Doc and drift tests | `docs/library.md` examples compile, `docs/cli.md` and `docs/javascript.md` match the code | `make test`, `make doc` |
| Differential | text, pictures, tables and page sizes against libmwaw on the public corpus; may not fall below `reports/*-baseline.txt` | `make corpus oracle`, `make differential` |
| Writer parity | HTML and SVG pages against our PDF pages, rendered and compared (ADR 0049) | `make writer-parity` (Docker) |
| Visual and print comparison | page 1 against AppleWorks's saved thumbnail; whole prints from AppleWorks in an emulator (ADR 0031) | `tools/visual/run.sh`, `tools/emulator/compare.sh` |
| **Browser end-to-end** | the real page in headless Chrome: viewer, embedding, `cwk serve`, the wasm exports (ADR 0053) | `make e2e` |
| Code coverage | lines and regions per crate run by the tests, against a committed baseline (ADR 0054) | `make code-coverage` (cargo-llvm-cov) |
| Fuzzing | `clarisworks::parse` under cargo-fuzz | `make fuzz` (nightly) |

## Browser end-to-end tests

Rust tests in `crates/e2e/tests/` drive headless Chrome through chromedriver (W3C WebDriver,
the `thirtyfour` crate). Each test serves `web/dist` itself from an in-process HTTPS server
under `/clarisworks-rs/` (as GitHub Pages does; a certificate made per run), opens a fresh
browser session and fails on any console error. `crates/clarisworks-wasm/tests/browser_test.rs`
runs the wasm exports (`parseToJson`, `plainText`, `renderPdf`, `renderHtml`, `renderSvg`,
`renderMarkdown`, and `ViewerDocument`'s `pageCount`, `pageSvg`, `documentInfo`) in Chrome with
wasm-bindgen-test.

| Test file | Covers |
|---|---|
| `landing_test.rs` | landing page (drop zone, privacy line, *View on GitHub* ribbon), *try a sample* shows the sample's text in the document frame |
| `tabs_test.rs` | all eight tabs for a word-processing, spreadsheet and painting document (built by the test builders), the number keys; public corpus files when `corpus/` exists |
| `help_test.rs` | the keyboard help: opened by the `? keys` link, closed by its close link, `Esc`, `?` and a click on the backdrop (regression of 2ab4992); `?` opens and closes it |
| `open_test.rs` | the file input; `?src=` on a CORS host (`view=text`, share button); a host without CORS (the message); `src=http://…` refused |
| `embed_test.rs` | `embed=1` (no sidebar, *open in full viewer*, *download*); `<clarisworks-viewer>` on a host page of another origin, by `src` and by `open()` over postMessage, answered `{kind, pages}` |
| `pages_test.rs` | the page grid: one cell per page of a multi-page synthetic letter, a click opens that page (the frame scrolled to `#page-N`, `?page=N`, `src` kept); `?page=N`, a page past the end (clamped, notice), the PDF at `#page=N` |
| `grid_keys_test.rs` | keys `g`, arrows, `Enter`, `n`, `p`, `Esc`; one cell for the sample, a sheet and a painting, one per slide of a presentation fixture |
| `info_pane_test.rs` | the info pane (`i`, `Esc`): kind, pages, version, the bitmap's thumbnail and download, page thumbnails that jump; embedded: closed at first, the element's `page` attribute and `clarisworks:goto` |
| `narrow_test.rs` | the pane lies over the page at phone width, the grid fits; with `CWK_E2E_SHOTS=<dir>` saves screenshots of the grid, the pane and the narrow layout (synthetic and public corpus files) |
| `downloads_test.rs` | the PDF link saves a complete PDF; the text and Markdown links save the text |
| `serve_test.rs` | `cwk serve` on a temp folder: the index lists exactly the documents, the document tab renders, the text tab |
| `harness_test.rs` | the console check catches an error; the site is a secure `https:` origin |

The tests run only with `CWK_E2E=1`. Without it (plain `cargo test`, `make check`) each one
prints `skipped …: browser e2e tests run with CWK_E2E=1` and passes. With it, a missing
browser, driver, `web/dist` or `cwk` binary fails, so CI cannot pass by skipping.

### Running them locally

Needs Chrome (or Chrome for Testing) and the chromedriver of the **same major version**, and
`wasm-bindgen-cli` at the `Cargo.lock` version (it brings `wasm-bindgen-test-runner`; `make
web` needs it anyway).

```sh
# A matching pair from Chrome for Testing (any version listed at
# https://googlechromelabs.github.io/chrome-for-testing/), outside the repository:
v=159.0.8154.112; d=${TMPDIR:-/tmp}/cft-$v; mkdir -p "$d" && cd "$d"
curl -fsSLO https://storage.googleapis.com/chrome-for-testing-public/$v/linux64/chrome-linux64.zip
curl -fsSLO https://storage.googleapis.com/chrome-for-testing-public/$v/linux64/chromedriver-linux64.zip
unzip -q chrome-linux64.zip && unzip -q chromedriver-linux64.zip && cd -

export CHROME=$d/chrome-linux64/chrome CHROMEDRIVER=$d/chromedriver-linux64/chromedriver
make e2e          # make web, then scripts/e2e.sh
make e2e-run      # the tests only, on the web/dist already built
```

| Variable | Default | What |
|---|---|---|
| `CHROMEDRIVER` | `chromedriver` on `PATH` | the driver |
| `CHROME` | the Chrome chromedriver finds | the browser binary |
| `E2E_THREADS` | 4 | browser tests at once (each has its own chromedriver and Chrome) |
| `CWK_BIN` | `cwk` in the target directory | the binary `serve_test` starts |
| `CWK_E2E` | unset | `1` runs the browser tests (`scripts/e2e.sh` sets it) |
| `CWK_E2E_SHOTS` | unset | a folder: `narrow_test` saves its screenshots there (`cwk-viewer-grid*.png`, `cwk-viewer-info*.png`) |

One test: `CWK_E2E=1 cargo test -p e2e --test help_test`. The whole run takes about two
minutes on the dev box with the cargo builds (28 page tests and 5 wasm tests in Chrome, 11
harness unit tests).

### In CI

`.github/workflows/web.yml` has an `e2e` job between the build and the Pages deploy: it
unpacks the very Pages artifact the deploy publishes into `web/dist`, installs Chrome for
Testing 159.0.8154.112 with its chromedriver (`browser-actions/setup-chrome`, pinned by
commit) and runs `make e2e-run`. The deploy needs it. It runs on pushes to `main` and by hand
only (no branch pushes, no pull requests).

### Writing one

Start with `let Some(h) = e2e::Harness::start("name", |site| site).await else { return; };`
(add files with `.file(name, bytes)`, host pages with `.page(name, html)`), then
`h.open_viewer("?query")`, `h.browser.click(css)`, `h.browser.wait_js("return …", what)`
(polls until truthy) and end with `h.finish().await` (fails on console errors). Fixtures:
the committed synthetic files (`e2e::paths::fixture`) or documents built with
`crates/clarisworks/tests/support` (`tests/common/synthetic.rs`); never private files. Use
`r##"…"##` for scripts, since CSS selectors start with `#`.

Wait for what the next step needs, not for a sign that comes earlier. The viewer shows a
file's name and enables its tabs as soon as it is chosen, but its grid and info buttons only
once the worker has opened it; WebDriver clicks a disabled button without effect, so a test
that clicked the info button in between waited 30 s for a pane that never opened (on CI's
slower runner only; `slow_open_test` delays the worker to show it). So
`synthetic::wait_opened` waits for the info button too, and `Browser::click` waits until its
element is enabled.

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

`make code-coverage` runs `cargo llvm-cov --workspace --exclude differential --exclude e2e
--json` (unit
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
| `clarisworks-wasm/src/lib.rs`, `viewer_bindings.rs`, `viewer_page_bindings.rs`, `viewer_office_bindings.rs` | `#[wasm_bindgen]` glue: compiled for `wasm32` only in use, exercised by `make wasm-smoke` under Node, not by `cargo test`. The viewer logic behind it (`viewer/`) is measured. A new glue file joins the pattern (ADR 0066). |
| `differential` | A comparison tool run by `make differential` against libmwaw; its own tests cover the pure parts. |
| `e2e` | The browser tests (ADR 0053) skip without `CWK_E2E=1`, so the default suite runs only their harness; `make e2e` is their measure (ADR 0066). |

No `coverage(off)` attributes are used.

### Where it stands

| Crate | Lines before | Lines at 257486d | Lines at c1aa313 | Lines at d32d570 | Lines now | Regions before | Regions at 257486d | Regions at c1aa313 | Regions at d32d570 | Regions now |
|---|---|---|---|---|---|---|---|---|---|---|
| clarisworks | 95.64 % | 98.96 % | 98.97 % | 98.85 % | 98.99 % | 91.02 % | 94.04 % | 94.05 % | 93.81 % | 94.07 % |
| clarisworks-render | 93.42 % | 98.13 % | 98.57 % | 98.72 % | 98.82 % | 92.58 % | 97.35 % | 97.81 % | 98.01 % | 98.10 % |
| clarisworks-wasm (viewer) | 94.22 % | 93.49 % | 100.00 % | 100.00 % | 100.00 % | 92.93 % | 91.44 % | 96.21 % | 96.21 % | 96.21 % |
| cwk-cli | 91.47 % | 92.71 % | 92.68 % | 92.68 % | 92.68 % | 87.32 % | 88.69 % | 88.62 % | 88.62 % | 88.62 % |

"Before" is main at 2ab4992, measured the same way. 257486d is main after the viewer grid,
spreadsheet print and text wrap merges (ADR 0060-0062, 0065), which added untested code and
failed the gate; "now" adds behaviour tests for it (viewer facts JSON, saved columns of older
files, inline objects with several or missing parts and cycles, linked frames beside wrap
objects and above footnotes, text boxes and pages crowded by wrap objects, sheet heading
sizes, SVG pictures and cells, the wasm viewer's warnings, notes and limits) and leaves the
new wasm glue out like the old (ADR 0066), which alone moves the wasm lines from 93.49 % to
96.47 %. Still missed there: guards a well-formed file cannot reach (a frame of a spreadsheet
the file lacks, a print range over 100,000 cells, header and footer taller than the page,
`serde_json` failing on the model) and the wrap settling rounds in `layout/wrap.rs`.

c1aa313 is the 1.0.0 candidate after the database field fonts and irregular wrap merges
(ADR 0063, 0064), whose new code failed the gate (render lines 98.57 % against 98.70 %);
the tests that followed it behaviour tests for it: a long database value left of the printer's imageable
area keeps both lines and is cut at the area's side and its box bottom, a database without
a print record is not cut, without a record list it prints in table order, a field without
its layout entry prints its frame only (public `notsort.db`, edited after parsing), and a
line whose tallest word flips the wrap objects it meets keeps the stretches of the taller
reading, a soft line break beside an object ends the line there (`fit_line`). Recorded as
not reachable there: the `else` of `frame_backdrop` in `build/db_items.rs` (a rectangle's
`shape_item` is always a shape) and the in-file unit tests' `panic!` arms of
`db_page_clip.rs`/`db_value_text.rs`. Reachable but still untested: a field in a part
without a record or group (`db_field.rs`), an object spanning two parts that cannot be cut
(`db_items.rs`), the last fill after four unsettled rounds taking no word
(`layout/wrap.rs`) and an irregular wrap of a polygon without points (`wrap_outline.rs`).

d32d570 is main after the database leads and drawing wrap merges (ADR 0067, 0068), whose
picture-text walk and database value runs failed the gate (parser lines 98.85 % against
98.97 %); "now" adds behaviour tests for them (`pict_text_test.rs`, `pict_walk_text_test.rs`, `db_value_runs_test.rs`,
`picture_text_fonts_corpus_test.rs`, `db_running_corpus_test.rs`): each text opcode
(`LongText`, `DHText`, `DVText`, `DHDVText`, continuing or not), `Origin` shifts adding up,
a string moved out of QuickDraw's coordinates left to the pixels, fonts named, renamed and
unnamed (classic numbers pick their families), an opcode of every data-length class
skipped, the picture cut at every length and opcodes claiming more data than it holds
giving no text, runs of styled values in generations 4–6 with none, one or many runs, counts
that do not fill the value, runs out of order and values cut short, picture frames with no
or too much width, and a footer taller than the page. They found one bug: a `FontName`
whose name was longer than its opcode took the next opcodes' bytes as the name. Recorded as
not reachable there: in `pict_text.rs` the count and string reads of a text opcode and the
checks of `make_inert` (the walk sized the opcode from that count), in `pict_walk.rs` the
overflow checks of an offset plus a 32-bit length on 64-bit targets, and in
`value_style_runs` the read of the runs after their count was read. Generation 4 and 6
styled values with runs appear in neither the public corpus nor the private set (only
generation 5 does), so their run sizes (12 and 18 bytes, as in a text zone) are tested on
synthetic values only.

What keeps the libraries from 99 %:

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
