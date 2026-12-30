//! Whether the browser tests run: only with `CWK_E2E=1`, and then everything they need must
//! be there (a missing piece fails loudly instead of skipping).

use crate::paths;
use std::path::{Path, PathBuf};

/// What a browser test needs.
#[derive(Debug, Clone)]
pub struct Setup {
    /// chromedriver: `CHROMEDRIVER`, else `chromedriver` on `PATH`.
    pub chromedriver: PathBuf,
    /// Chrome: `CHROME`, else whatever chromedriver finds (the system Chrome).
    pub chrome: Option<PathBuf>,
    /// The built viewer, `web/dist`.
    pub dist: PathBuf,
}

/// True when `CWK_E2E=1` asks for the browser tests.
#[must_use]
pub fn enabled() -> bool {
    std::env::var("CWK_E2E").is_ok_and(|v| v == "1")
}

/// The setup for `test`, or `None` (with a note on stderr) when e2e tests are off.
///
/// # Panics
///
/// With `CWK_E2E=1`, when chromedriver, `CHROME` or `web/dist` is missing.
#[must_use]
pub fn setup(test: &str) -> Option<Setup> {
    if !enabled() {
        eprintln!("skipped {test}: browser e2e tests run with CWK_E2E=1 (`make e2e`, docs/testing.md)");
        return None;
    }
    let chromedriver = std::env::var_os("CHROMEDRIVER")
        .map(PathBuf::from)
        .or_else(|| on_path("chromedriver"))
        .unwrap_or_else(|| panic!("CWK_E2E=1 but no chromedriver: set CHROMEDRIVER or put it on PATH"));
    assert!(
        chromedriver.is_file(),
        "CHROMEDRIVER {} is not a file",
        chromedriver.display()
    );
    let chrome = std::env::var_os("CHROME").map(PathBuf::from);
    if let Some(chrome) = &chrome {
        assert!(chrome.is_file(), "CHROME {} is not a file", chrome.display());
    }
    let dist = paths::dist();
    assert!(
        dist.join("index.html").is_file() && dist.join("pkg/clarisworks_wasm_bg.wasm").is_file(),
        "CWK_E2E=1 but {} is not built: run `make web`",
        dist.display()
    );
    Some(Setup {
        chromedriver,
        chrome,
        dist,
    })
}

fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| Path::is_file(candidate))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_missing_program_is_not_found_on_path() {
        assert!(super::on_path("cwk-e2e-no-such-program").is_none());
    }
}
