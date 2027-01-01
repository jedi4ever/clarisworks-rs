//! The frame of the viewer pages (index, file page): the shortcut help and the one script.
//! `/html` never goes through here: the document HTML stays script-free (ADR 0022).

use super::assets::{APP_JS_PATH, PAGES_JS_PATH};
use super::html::esc;
use super::style::STYLE;
use std::fmt::Write;

/// The shortcuts, as (keys, what) rows of the help overlay; static text only.
pub const SHORTCUTS: [(&str, &str); 14] = [
    ("<kbd>\u{2190}</kbd> <kbd>k</kbd>", "previous document, same tab"),
    ("<kbd>\u{2192}</kbd> <kbd>j</kbd>", "next document, same tab"),
    (
        "<kbd>1</kbd> \u{2026} <kbd>8</kbd>",
        "switch tab (dashed tabs are empty)",
    ),
    (
        "<kbd>g</kbd>",
        "all pages as a grid: arrows, <kbd>Home</kbd>, <kbd>End</kbd>, <kbd>PgUp</kbd>, \
<kbd>PgDn</kbd> move, <kbd>Enter</kbd> opens a page, <kbd>Esc</kbd> or <kbd>g</kbd> goes back",
    ),
    (
        "<kbd>i</kbd>",
        "info pane: facts, pictures and pages of the document (<kbd>Esc</kbd> closes it)",
    ),
    (
        "<kbd>n</kbd> <kbd>p</kbd>",
        "next or previous page (document and pdf tabs; the address keeps <code>?page=N</code>)",
    ),
    (
        "<kbd>d</kbd>",
        "download menu: PDF, Word, Excel, HTML, Markdown, text, JSON; it opens on what the tab \
shows, <kbd>\u{2191}</kbd> <kbd>\u{2193}</kbd> move, <kbd>Enter</kbd> saves, <kbd>Esc</kbd> closes",
    ),
    (
        "<kbd>u</kbd> <kbd>Esc</kbd> <kbd>\u{232b}</kbd>",
        "back to the index, at this file",
    ),
    (
        "<kbd>\u{2191}</kbd> <kbd>\u{2193}</kbd> <kbd>k</kbd> <kbd>j</kbd>",
        "index: move the selection",
    ),
    ("<kbd>Enter</kbd>", "index: open the selected file"),
    ("<kbd>/</kbd>", "focus the search (filters as you type)"),
    ("<kbd>Esc</kbd> in the search", "leave the search box"),
    (
        "<kbd>Esc</kbd> with the menu, grid or pane open",
        "close the download menu, then the grid, then the pane",
    ),
    ("<kbd>?</kbd>", "show or hide this help"),
];

fn help() -> String {
    let mut rows = String::new();
    for (keys, what) in SHORTCUTS {
        let _ = write!(rows, "<tr><td>{keys}</td><td>{what}</td></tr>");
    }
    format!(
        "<div id=\"help\" role=\"dialog\" aria-label=\"Keyboard shortcuts\"><div class=\"box\">\
<h2>Keyboard shortcuts</h2><table>{rows}</table><p class=\"meta\">Shortcuts need JavaScript; \
every action is also a link. After a click inside the document frame the frame has the \
keyboard: click outside it to use the shortcuts again.</p>\
<p><a href=\"#\" data-nav=\"close-help\">close</a></p></div></div>"
    )
}

/// A complete viewer page: `kind` (`index` or `file`) names the page for the script; file
/// pages also load the page grid's module (ADR 0065).
#[must_use]
pub fn viewer_page(title: &str, kind: &str, body: &str) -> String {
    let pages = if kind == "file" {
        format!("<script type=\"module\" src=\"{PAGES_JS_PATH}\"></script>")
    } else {
        String::new()
    };
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{} - cwk serve</title><style>{STYLE}</style>\
<script src=\"{APP_JS_PATH}\" defer></script>{pages}</head>\
<body class=\"{kind}\" data-page=\"{kind}\">{body}{}</body></html>",
        esc(title),
        help()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_escapes_the_title_and_loads_only_the_own_script() {
        let html = viewer_page("<i>x</i>", "file", "");
        assert!(html.contains("<title>&lt;i&gt;x&lt;/i&gt; - cwk serve</title>"));
        assert_eq!(html.matches("<script").count(), 2);
        assert!(html.contains("<script type=\"module\" src=\"/assets/pages.js\"></script>"));
        assert_eq!(viewer_page("x", "index", "").matches("<script").count(), 1);
        assert!(html.contains("data-page=\"file\""));
        assert!(html.contains("<div id=\"help\" role=\"dialog\""));
    }
}
