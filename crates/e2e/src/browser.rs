//! A headless Chrome session through chromedriver (W3C `WebDriver`, via `thirtyfour`).

use crate::driver::{capabilities, free_port, truthy};
use crate::gate::Setup;
use serde_json::Value;
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use thirtyfour::{By, Capabilities, WebDriver};

/// How long a wait for the page may take (a debug-free release wasm opens a file in < 1 s).
pub const WAIT: Duration = Duration::from_secs(30);

/// One chromedriver process and its browser session; dropped, it ends both.
pub struct Browser {
    client: Option<WebDriver>,
    driver: Child,
    /// Where the browser saves downloads (a scratch dir, removed with the session).
    pub downloads: PathBuf,
}

impl Browser {
    /// Starts chromedriver on a free port and opens a session.
    ///
    /// # Panics
    ///
    /// When chromedriver does not start or refuses the session (version mismatch with Chrome).
    pub async fn start(setup: &Setup) -> Self {
        let port = free_port();
        let downloads = crate::paths::scratch_dir("downloads");
        let driver = Command::new(&setup.chromedriver)
            .arg(format!("--port={port}"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("start {}: {e}", setup.chromedriver.display()));
        let deadline = Instant::now() + Duration::from_secs(15);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(
                Instant::now() < deadline,
                "chromedriver did not listen on port {port}"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        // A loaded machine sometimes drops the first session request ("error sending
        // request"); a version mismatch fails every attempt, so three tries keep that loud.
        let mut attempt = 0;
        let client = loop {
            let caps = Capabilities::from(capabilities(setup, &downloads));
            match WebDriver::new(format!("http://127.0.0.1:{port}"), caps).await {
                Ok(client) => break client,
                Err(e) if attempt < 2 => {
                    attempt += 1;
                    eprintln!("WebDriver session attempt {attempt} failed, retrying: {e}");
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
                Err(e) => {
                    panic!("WebDriver session (Chrome and chromedriver versions must match): {e}")
                }
            }
        };
        Self {
            client: Some(client),
            driver,
            downloads,
        }
    }

    /// The `WebDriver` session (frames, keys, actions, logs).
    ///
    /// # Panics
    ///
    /// Never: the session is only taken when the browser closes.
    #[must_use]
    pub fn client(&self) -> &WebDriver {
        self.client.as_ref().expect("an open session")
    }

    /// Navigates to `url`.
    ///
    /// # Panics
    ///
    /// When the navigation fails.
    pub async fn goto(&self, url: &str) {
        self.client()
            .goto(url)
            .await
            .unwrap_or_else(|e| panic!("goto {url}: {e}"));
    }

    /// Runs `script` (a function body: `return …`) in the page and returns its value.
    ///
    /// # Panics
    ///
    /// When the script throws.
    pub async fn js(&self, script: &str) -> Value {
        self.client()
            .execute(script, Vec::new())
            .await
            .unwrap_or_else(|e| panic!("script failed: {e}\n{script}"))
            .json()
            .clone()
    }

    /// Like [`Browser::js`] with an async script: it gets `arguments[0]` as its callback.
    ///
    /// # Panics
    ///
    /// When the script throws or times out.
    pub async fn js_async(&self, script: &str) -> Value {
        self.client()
            .execute_async(script, Vec::new())
            .await
            .unwrap_or_else(|e| panic!("async script failed: {e}\n{script}"))
            .json()
            .clone()
    }

    /// Polls `script` until it returns something truthy (not false/null/""/0) and returns it.
    ///
    /// # Panics
    ///
    /// After [`WAIT`], naming `what` and the last value.
    pub async fn wait_js(&self, script: &str, what: &str) -> Value {
        let deadline = Instant::now() + WAIT;
        loop {
            let value = self.js(script).await;
            if truthy(&value) {
                return value;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what} (last value {value})"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Clicks the element `css` names.
    ///
    /// # Panics
    ///
    /// When there is no such element, it stays disabled for [`WAIT`] (`WebDriver` clicks a
    /// disabled button without effect, so a test would wait in vain for what it opens) or it
    /// cannot be clicked. An element the page replaced between finding and clicking (the tab
    /// bar re-renders) is found again, up to 5 times.
    pub async fn click(&self, css: &str) {
        let script = format!("const e = document.querySelector({css:?}); return e !== null && !e.disabled");
        self.wait_js(&script, &format!("{css} to be enabled")).await;
        for _ in 0..5 {
            let element = self
                .client()
                .find(By::Css(css))
                .await
                .unwrap_or_else(|e| panic!("find {css}: {e}"));
            match element.click().await {
                Ok(()) => return,
                Err(e) if e.to_string().contains("stale element") => {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                Err(e) => panic!("click {css}: {e}"),
            }
        }
        panic!("click {css}: the element kept going stale");
    }

    /// Ends the session and chromedriver.
    pub async fn close(mut self) {
        if let Some(client) = self.client.take() {
            let _ = client.quit().await;
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // A session still open (a test that panicked) quits on drop, while chromedriver lives.
        drop(self.client.take());
        let _ = self.driver.kill();
        let _ = self.driver.wait();
        let _ = std::fs::remove_dir_all(&self.downloads);
    }
}
