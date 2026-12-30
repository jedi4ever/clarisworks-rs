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
| Fuzzing | `clarisworks::parse` under cargo-fuzz | `make fuzz` (nightly) |

## Browser end-to-end tests

Rust tests in `crates/e2e/tests/` drive headless Chrome through chromedriver (W3C WebDriver,
the `thirtyfour` crate). Each test serves `web/dist` itself from an in-process HTTPS server
under `/clarisworks-rs/` (as GitHub Pages does; a certificate made per run), opens a fresh
browser session and fails on any console error. `crates/clarisworks-wasm/tests/browser_test.rs`
runs the wasm exports (`parseToJson`, `plainText`, `renderPdf`, `renderHtml`, `renderSvg`,
`renderMarkdown`) in Chrome with wasm-bindgen-test.

| Test file | Covers |
|---|---|
| `landing_test.rs` | landing page (drop zone, privacy line, *View on GitHub* ribbon), *try a sample* shows the sample's text in the document frame |
| `tabs_test.rs` | all eight tabs for a word-processing, spreadsheet and painting document (built by the test builders), the number keys; public corpus files when `corpus/` exists |
| `help_test.rs` | the keyboard help: opened by the `? keys` link, closed by its close link, `Esc`, `?` and a click on the backdrop (regression of 2ab4992); `?` opens and closes it |
| `open_test.rs` | the file input; `?src=` on a CORS host (`view=text`, share button); a host without CORS (the message); `src=http://…` refused |
| `embed_test.rs` | `embed=1` (no sidebar, *open in full viewer*, *download*); `<clarisworks-viewer>` on a host page of another origin, by `src` and by `open()` over postMessage, answered `{kind, pages}` |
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

One test: `CWK_E2E=1 cargo test -p e2e --test help_test`. The whole run takes about two
minutes on the dev box with the cargo builds (20 page tests and 4 wasm tests in Chrome, 11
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
