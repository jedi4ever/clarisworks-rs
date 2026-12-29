//! The file page: the document's name, previous/next links, the tabs and the current tab.

use super::convert::{Step, StepOutput};
use super::html::{esc, href, page, problems};
use super::tabs::tab_body;
use std::fmt::Write;

/// The tabs, in order; the first is the default.
pub const TABS: [&str; 7] = ["document", "info", "text", "tables", "pictures", "pdf", "json"];

/// What the file page shows.
#[derive(Debug, Clone)]
pub struct FileView {
    /// Path relative to the root, as requested.
    pub path: String,
    pub tab: &'static str,
    pub query: String,
    pub encoding: &'static str,
    pub previous: Option<String>,
    pub following: Option<String>,
}

/// The tab named `name`, or the default tab.
#[must_use]
pub fn tab_named(name: &str) -> &'static str {
    TABS.into_iter().find(|tab| *tab == name).unwrap_or(TABS[0])
}

/// The conversion behind a tab (`None` for the document tab: its frame loads `/html`).
#[must_use]
pub fn step_for(tab: &str, encoding: &'static str) -> Option<Step> {
    match tab {
        "info" => Some(Step::Info),
        "text" => Some(Step::Text(encoding)),
        "tables" => Some(Step::Tables(encoding)),
        "pictures" => Some(Step::Pictures),
        "pdf" => Some(Step::Pdf(encoding)),
        "json" => Some(Step::Json),
        _ => None,
    }
}

fn navigation(view: &FileView) -> String {
    let link = |target: &Option<String>, label: &str| match target {
        None => format!("<span class=\"meta\">{label}</span>"),
        Some(target) => format!(
            "<a href=\"{}\" title=\"{}\">{label}</a>",
            href("/file", &[("p", target), ("tab", view.tab), ("q", &view.query)]),
            esc(target)
        ),
    };
    format!(
        "<nav class=\"steps\"><a href=\"{}\">index</a> {} {}</nav>",
        href("/", &[("q", &view.query)]),
        link(&view.previous, "\u{2190} previous"),
        link(&view.following, "next \u{2192}")
    )
}

/// The whole page for `view`, with the tab's output.
#[must_use]
pub fn file_page(view: &FileView, output: &StepOutput) -> String {
    let mut tabs = String::new();
    for name in TABS {
        let class = if name == view.tab { "current" } else { "" };
        let link = href("/file", &[("p", &view.path), ("tab", name), ("q", &view.query)]);
        let _ = write!(tabs, "<a class=\"{class}\" href=\"{link}\">{name}</a>");
    }
    let header = format!(
        "<header><h1>{}</h1></header>{}",
        esc(&view.path),
        navigation(view)
    );
    let body = format!(
        "{header}<nav class=\"tabs\">{tabs}</nav>{}{}",
        problems(view.tab, output),
        tab_body(view, output)
    );
    page(&view.path, &body)
}
