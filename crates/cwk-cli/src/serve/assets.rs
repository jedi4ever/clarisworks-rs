//! The viewer's one static script (ADR 0022), compiled into the binary: keyboard shortcuts
//! and filter-as-you-type. It holds no document names or text; the pages work without it.

use super::http::Response;

/// URL of the script, the only `<script src>` the viewer pages carry.
pub const APP_JS_PATH: &str = "/assets/app.js";

/// The script itself (`crates/cwk-cli/src/serve/app.js`, checked by `node --check`).
pub const APP_JS: &str = include_str!("app.js");

/// The static asset at `path`, or 404.
#[must_use]
pub fn static_asset(path: &str) -> Response {
    if path == APP_JS_PATH {
        Response::new(200, "text/javascript; charset=utf-8", APP_JS.as_bytes().to_vec())
    } else {
        Response::status(404)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_has_no_markup_and_no_remote_loads() {
        assert!(!APP_JS.contains("</script"));
        for needle in [
            "http:",
            "https:",
            "fetch(",
            "XMLHttpRequest",
            "eval(",
            "innerHTML",
        ] {
            assert!(!APP_JS.contains(needle), "{needle}");
        }
    }
}
