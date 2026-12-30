//! Browser end-to-end tests of the static web viewer, its embedding API and `cwk serve`
//! (ADR 0053, `docs/testing.md`).
//!
//! The tests in `tests/` drive a real headless Chrome through chromedriver over the W3C
//! `WebDriver` protocol ([`thirtyfour`]). The viewer's `web/dist` is served by an in-process
//! HTTPS server ([`site`]) under `/clarisworks-rs/`, as on GitHub Pages; `cwk serve` runs
//! as the built binary ([`serve`]). Only synthetic files from the repository are used.
//!
//! Every test starts with [`Harness::start`] (or [`gate::setup`]), which returns `None` and
//! prints why unless `CWK_E2E=1`; with `CWK_E2E=1` a missing browser, driver or `web/dist`
//! fails the test, so CI never passes by skipping.
#![warn(missing_docs)]

pub mod browser;
pub mod console;
pub mod downloads;
pub mod driver;
pub mod gate;
pub mod http;
pub mod paths;
pub mod serve;
pub mod site;
pub mod tls;

pub use browser::Browser;
pub use site::{Site, SiteBuilder};

/// A browser session on a running test site.
pub struct Harness {
    /// The HTTPS site (viewer, extra files and host pages).
    pub site: Site,
    /// The headless Chrome session.
    pub browser: Browser,
}

impl Harness {
    /// Serves `web/dist` (plus what `extra` adds) and opens a browser, or `None` with a
    /// printed reason when e2e tests are not enabled.
    ///
    /// # Panics
    ///
    /// With `CWK_E2E=1`, when the browser, chromedriver or `web/dist` is missing.
    pub async fn start(test: &str, extra: impl FnOnce(SiteBuilder) -> SiteBuilder) -> Option<Self> {
        let setup = gate::setup(test)?;
        let site = extra(Site::builder(setup.dist.clone())).start();
        let browser = Browser::start(&setup).await;
        Some(Self { site, browser })
    }

    /// Opens the viewer with `query` (e.g. `""`, `"?embed=1"`) and waits until its script ran.
    pub async fn open_viewer(&self, query: &str) {
        let url = format!("{}{query}", self.site.viewer_url());
        self.browser.goto(&url).await;
        self.browser
            .wait_js("return Boolean(window.cwkViewer)", "the viewer's script to run")
            .await;
    }

    /// Fails the test when the page logged an error; then closes the browser.
    ///
    /// # Panics
    ///
    /// When the console has errors.
    pub async fn finish(self) {
        let errors = self.browser.console_errors().await;
        self.browser.close().await;
        assert!(errors.is_empty(), "console errors: {errors:#?}");
    }
}
