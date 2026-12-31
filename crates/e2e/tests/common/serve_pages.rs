//! Helpers of the `cwk serve` page grid and info pane tests (ADR 0065): a served temp root of
//! synthetic documents, keys to the page, where the page is, screenshots.
// Shared by several test files; each uses only some of the helpers.
#![allow(dead_code)]

use crate::synthetic;
use e2e::serve::CwkServe;
use e2e::Browser;
use serde_json::Value;
use std::path::PathBuf;
use thirtyfour::By;

/// `cwk serve` on a scratch root holding `long.cwk` (several pages), `paint.cwk` (one
/// bitmap) and `sheet.cwk`, and a browser; the root goes with [`Served::finish`].
pub struct Served {
    pub server: CwkServe,
    pub browser: Browser,
    root: PathBuf,
}

impl Served {
    pub async fn start(test: &str) -> Option<Self> {
        let setup = e2e::gate::setup(test)?;
        let cwk = e2e::paths::cwk_binary()
            .expect("CWK_E2E=1 but no cwk binary: `cargo build -p cwk-cli` or set CWK_BIN");
        let root = e2e::paths::scratch_dir(test);
        let files = vec![
            ("long.cwk", synthetic::long_letter()),
            ("paint.cwk", synthetic::painting_document()),
            ("sheet.cwk", synthetic::spreadsheet()),
        ];
        synthetic::write_files(&root, files);
        let server = CwkServe::start(&cwk, &root);
        let browser = Browser::start(&setup).await;
        Some(Self {
            server,
            browser,
            root,
        })
    }

    /// Opens `/file?<query>` and waits until the script has the document's facts.
    pub async fn open(&self, query: &str) {
        self.browser
            .goto(&format!("{}file?{query}", self.server.url))
            .await;
        self.browser
            .wait_js(
                r#"return !document.getElementById("grid-button").disabled"#,
                "the grid button to come on",
            )
            .await;
    }

    pub async fn js(&self, script: &str) -> Value {
        self.browser.js(script).await
    }

    pub async fn wait(&self, script: &str, what: &str) -> Value {
        self.browser.wait_js(script, what).await
    }

    /// Sends `key` to the focused element (the grid moves the focus between its cells).
    pub async fn press(&self, key: &str) {
        let active = self.browser.client().active_element().await.expect("focus");
        active.send_keys(key).await.expect("send the key");
    }

    /// Sends `key` to the page itself (focus off the frame and the buttons first).
    pub async fn key(&self, key: &str) {
        self.js("document.activeElement && document.activeElement.blur(); return 0")
            .await;
        let body = self.browser.client().find(By::Css("body")).await.expect("body");
        body.send_keys(key).await.expect("send the key");
    }

    /// `?page=` of the address, the pager's input and the document frame's fragment.
    pub async fn where_now(&self) -> Value {
        self.js(
            r#"const f = document.querySelector("iframe.document"), i = document.getElementById("page-input");
            return { url: new URL(location.href).searchParams.get("page"), input: i && i.value,
                frame: f && f.getAttribute("src").replace(/^[^#]*/, "") }"#,
        )
        .await
    }

    /// The pager's page count (" of N"), once it is known.
    pub async fn count(&self) -> u64 {
        let of = self
            .wait(
                r#"const of = document.querySelector(".pager .of"); return of && of.textContent.trim()"#,
                "the pager's count",
            )
            .await;
        of.as_str().unwrap().trim_start_matches("of ").parse().unwrap()
    }

    /// Saves `~/images`-style screenshots when `CWK_E2E_SHOTS=<dir>` is set.
    pub async fn shot(&self, name: &str) {
        let Some(dir) = std::env::var_os("CWK_E2E_SHOTS") else {
            return;
        };
        self.wait(
            r#"return [...document.querySelectorAll("img.thumb")].filter((i) => i.getBoundingClientRect().top < innerHeight).every((i) => i.complete && i.src)"#,
            "the visible thumbnails",
        )
        .await;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let path = PathBuf::from(dir).join(format!("{name}.png"));
        self.browser.client().screenshot(&path).await.expect("screenshot");
        eprintln!("saved {}", path.display());
    }

    pub async fn size(&self, width: u32, height: u32) {
        self.browser
            .client()
            .set_window_rect(0, 0, width, height)
            .await
            .expect("window size");
    }

    /// Closes the browser and the server, removes the root; fails on console errors.
    pub async fn finish(self) {
        let errors: Vec<String> = (self.browser.console_errors().await.into_iter())
            .filter(|e| !e.contains("/favicon.ico "))
            .collect();
        self.browser.close().await;
        drop(self.server);
        std::fs::remove_dir_all(&self.root).expect("remove the scratch root");
        assert!(errors.is_empty(), "console errors: {errors:#?}");
    }
}
