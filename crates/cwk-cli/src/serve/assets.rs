//! The viewer's static scripts (ADR 0022, ADR 0065), compiled into the binary: `app.js`
//! (keyboard shortcuts, filter-as-you-type), `pages.js` (the file page's grid, info pane and
//! pager) and the web viewer's own modules it imports (`web/src/lib`, the same files the
//! static viewer ships). They hold no document names or text; the pages work without them.

use super::http::Response;

/// URL of the shortcut script, on every viewer page.
pub const APP_JS_PATH: &str = "/assets/app.js";
/// URL of the file page's module script.
pub const PAGES_JS_PATH: &str = "/assets/pages.js";

/// The script itself (`crates/cwk-cli/src/serve/app.js`, checked by `node --check`).
pub const APP_JS: &str = include_str!("app.js");

/// Every script served under `/assets/`, by path: ours, then the web viewer's modules.
pub const SCRIPTS: [(&str, &str); 11] = [
    (APP_JS_PATH, APP_JS),
    (PAGES_JS_PATH, include_str!("pages.js")),
    (
        "/assets/lib/dom.js",
        include_str!("../../../../web/src/lib/dom.js"),
    ),
    (
        "/assets/lib/download-menu.js",
        include_str!("../../../../web/src/lib/download-menu.js"),
    ),
    (
        "/assets/lib/facts.js",
        include_str!("../../../../web/src/lib/facts.js"),
    ),
    (
        "/assets/lib/files.js",
        include_str!("../../../../web/src/lib/files.js"),
    ),
    (
        "/assets/lib/grid.js",
        include_str!("../../../../web/src/lib/grid.js"),
    ),
    (
        "/assets/lib/info-pane.js",
        include_str!("../../../../web/src/lib/info-pane.js"),
    ),
    (
        "/assets/lib/page-nav.js",
        include_str!("../../../../web/src/lib/page-nav.js"),
    ),
    (
        "/assets/lib/page-url.js",
        include_str!("../../../../web/src/lib/page-url.js"),
    ),
    (
        "/assets/lib/thumbs.js",
        include_str!("../../../../web/src/lib/thumbs.js"),
    ),
];

/// The static asset at `path` (an exact match, so no path reaches the file system), or 404.
#[must_use]
pub fn static_asset(path: &str) -> Response {
    SCRIPTS.iter().find(|(served, _)| *served == path).map_or_else(
        || Response::status(404),
        |(_, script)| Response::new(200, "text/javascript; charset=utf-8", script.as_bytes().to_vec()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scripts_have_no_markup_and_no_remote_loads() {
        for (path, script) in SCRIPTS {
            assert!(!script.contains("</script"), "{path}");
            for needle in [
                "http:",
                "https:",
                "XMLHttpRequest",
                "eval(",
                "innerHTML",
                "import(",
            ] {
                assert!(!script.contains(needle), "{path}: {needle}");
            }
            // Only pages.js asks the server for anything, and only for its own routes.
            let fetches = script.matches("fetch(").count();
            assert_eq!(fetches, usize::from(path == PAGES_JS_PATH), "{path}");
        }
    }

    #[test]
    fn every_import_is_served() {
        for (path, script) in SCRIPTS {
            let folder = &path[..=path.rfind('/').unwrap()];
            for line in script.lines().filter(|l| l.starts_with("import ")) {
                let target = line.rsplit_once(" from \"./").unwrap().1.trim_end_matches("\";");
                let served = format!("{folder}{target}");
                assert_eq!(static_asset(&served).status, 200, "{path} imports {served}");
            }
        }
    }

    #[test]
    fn only_listed_paths_are_served() {
        for path in [
            "/assets/",
            "/assets/lib/",
            "/assets/lib/app.js",
            "/assets/../Cargo.toml",
            "/assets/lib/../app.js",
        ] {
            assert_eq!(static_asset(path).status, 404, "{path}");
        }
        assert_eq!(
            static_asset("/assets/lib/grid.js").content_type,
            "text/javascript; charset=utf-8"
        );
    }
}
