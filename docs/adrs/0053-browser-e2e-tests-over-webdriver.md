# 0053. Browser end-to-end tests in Rust over WebDriver

Status: accepted (2026-12-30).

## Context

The web viewer (ADR 0032), its embedding API (ADR 0050) and `cwk serve` (ADR 0019) were
tested by Node unit tests of their JavaScript modules and Rust tests of the server's HTML,
plus checks by hand in headless Chromium. A regression of the whole page slipped through: the
keyboard help opened with the `? keys` link did not close again (fixed in 2ab4992), which no
unit test could see because it was the interplay of a link, `:target` CSS and
`history.replaceState`. The maintainer asked for end-to-end tests, written in Rust, driving
Chrome, "the standard approach for e2e testing for rust projects".

The usual Rust choices:

| Option | What | Catch |
|---|---|---|
| WebDriver client ([fantoccini](https://crates.io/crates/fantoccini), [thirtyfour](https://crates.io/crates/thirtyfour)) + chromedriver | the W3C standard protocol; the same as Selenium, any browser with a driver | one more process (chromedriver), whose major version must match Chrome's |
| CDP client ([chromiumoxide](https://crates.io/crates/chromiumoxide), headless_chrome) | Chrome DevTools Protocol over a websocket, no driver | Chrome-only, an unversioned protocol that changes with Chrome; larger crates; less common in CI recipes |
| [wasm-bindgen-test](https://crates.io/crates/wasm-bindgen-test) | Rust `#[test]`s compiled to wasm, run in a browser by `wasm-bindgen-test-runner` (itself a WebDriver client of chromedriver) | tests the wasm functions, not the page |

## Decision

1. **WebDriver through chromedriver, with thirtyfour** (`=0.38.4`, `default-features = false,
   features = ["reqwest"]`), in a new unpublished workspace crate `crates/e2e`. WebDriver is
   the W3C standard, stable across Chrome releases, the protocol CI images and
   `browser-actions/setup-chrome` provide a driver for, and the one wasm-bindgen-test already
   uses, so one chromedriver serves both layers. thirtyfour is the most used Rust WebDriver
   client (Selenium-like API, browser log, actions, frames built in). Only its plain-HTTP
   client is enabled: chromedriver listens on 127.0.0.1, so no TLS client, no driver manager
   that downloads binaries at run time, no BiDi/CDP websockets. fantoccini was tried first
   and dropped: it depends on Mozilla's `webdriver` crate, which is MPL-2.0, refused by
   `make deny` (permissive licences only, ADR 0048). CDP (chromiumoxide) was not chosen:
   Chrome-only and more fragile across versions, and nothing here needs it (console errors
   come from chromedriver's log endpoint, `goog:loggingPrefs`; downloads from the
   `download.default_directory` preference).
2. **The site is served by the tests themselves, over HTTPS**: a small std-thread server
   (`crates/e2e/src/site.rs`, our own minimal HTTP/1.1) serves `web/dist` under
   `/clarisworks-rs/` as GitHub Pages does, plus test files with and without
   `Access-Control-Allow-Origin` and host pages. HTTPS is required, not decoration: `?src=`
   and `<clarisworks-viewer>` accept only `https:` URLs. TLS is rustls (`=0.23.46`, ring
   provider) with a certificate rcgen (`=0.14.12`) makes per run for `localhost` and
   `127.0.0.1`; the session sets the W3C capability `acceptInsecureCerts`. `127.0.0.1` and
   `localhost` are two origins, so the custom element runs on a host page of another origin
   than the viewer, as on a real site. No Python, no private key in the repository.
3. **wasm-bindgen-test** (`=0.3.81`, the release of wasm-bindgen 0.2.131) for the
   `clarisworks-wasm` exports in headless Chrome (`crates/clarisworks-wasm/tests/browser_test.rs`,
   `wasm32` only, a target-specific dev-dependency, so the native build is untouched).
4. **Opt-in, never silently skipped in CI.** The browser tests run only with `CWK_E2E=1`
   (`make e2e`); without it each prints `skipped …: browser e2e tests run with CWK_E2E=1`
   and passes, so `make check` and the hooks need no browser and no `web/dist`. With
   `CWK_E2E=1` a missing chromedriver, `CHROME`, `web/dist` or `cwk` binary fails the test.
   The optional public-corpus test skips (with a note) when `corpus/` is absent; nothing
   private is ever used: fixtures are the committed synthetic files and documents built at
   run time with the parser's own test builders.
5. **CI**: a job `e2e` in `.github/workflows/web.yml`, after the build job, runs `make
   e2e-run` against the very Pages artifact the deploy publishes, with Chrome for Testing
   159.0.8154.112 and its chromedriver from `browser-actions/setup-chrome` (pinned by commit,
   v2.2.0). The deploy needs it. Like the rest of the workflow it runs on pushes to `main`
   and by hand only.
6. Chrome runs with `--headless=new --no-sandbox`: GitHub's Ubuntu runners restrict the
   user namespaces Chrome's sandbox needs; the browser only ever opens our own test site.

## Consequences

- `make e2e` (build) / `make e2e-run` (tests only) cover the landing page, *try a sample*,
  all eight tabs on word-processing, spreadsheet and painting documents, the help overlay's
  four ways to close (the 2ab4992 regression, verified to fail on the old code), the file
  input, `?src=` (CORS host, CORS-less host, `http:` refused), `embed=1`, the custom element
  with `src` and with `open()` over postMessage (`{kind, pages}`), PDF/text/Markdown
  downloads as saved files, `cwk serve`, and every page's console free of errors.
- About 130 test-only crates enter `Cargo.lock` (reqwest, hyper, tokio, rustls, ring,
  wasm-bindgen-test), all passing `make deny`;
  none ships in `cwk`, the wasm module or the desktop app. ring builds C code with `cc`.
- chromedriver's major version must match Chrome's; locally set `CHROME`/`CHROMEDRIVER` to a
  matching pair (`docs/testing.md`).
- Found on the way: `cwk serve` answers the browser's automatic `/favicon.ico` with 404,
  which Chrome logs as a console error; the serve test ignores that one request.
