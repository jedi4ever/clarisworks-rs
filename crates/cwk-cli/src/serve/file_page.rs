//! The file page: folder sidebar, a sticky bar (breadcrumbs, tabs, previous/next, positions)
//! and the current tab.

use super::convert::{Step, StepOutput};
use super::file_nav::{breadcrumbs, sidebar, steps};
use super::html::{href, problems};
use super::tabs::tab_body;
use super::viewer_frame::viewer_page;
use std::fmt::Write;

pub use super::file_view::FileView;

/// The tabs, in order; the first is the default.
pub const TABS: [&str; 8] = [
    "document", "info", "text", "tables", "pictures", "pdf", "json", "markdown",
];

/// The tab named `name`, or the default tab.
#[must_use]
pub fn tab_named(name: &str) -> &'static str {
    TABS.into_iter().find(|tab| *tab == name).unwrap_or(TABS[0])
}

/// The tabs named in `names` (space-separated; unknown names are ignored).
#[must_use]
pub fn tabs_named(names: &str) -> Vec<&'static str> {
    names
        .split_whitespace()
        .filter_map(|name| TABS.into_iter().find(|tab| *tab == name))
        .collect()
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
        "markdown" => Some(Step::MarkdownBundle(encoding)),
        _ => None,
    }
}

/// The tab links; `data-tab` is the number key, empty tabs are disabled (no link).
fn tabs(view: &FileView) -> String {
    let mut out = String::from("<nav class=\"tabs\" aria-label=\"tabs\">");
    for (number, name) in (1..).zip(TABS) {
        if view.empty_tabs.contains(&name) && name != view.tab {
            let _ = write!(
                out,
                "<span class=\"tab disabled\" aria-disabled=\"true\" data-tab=\"{number}\" \
title=\"no {name} in this document\">{name}</span>"
            );
            continue;
        }
        let class = if name == view.tab {
            " class=\"current\""
        } else {
            ""
        };
        let link = href("/file", &[("p", &view.path), ("tab", name), ("q", &view.query)]);
        let _ = write!(out, "<a{class} data-tab=\"{number}\" href=\"{link}\">{name}</a>");
    }
    out.push_str("</nav>");
    out
}

/// The whole page for `view`, with the tab's output.
#[must_use]
pub fn file_page(view: &FileView, output: &StepOutput) -> String {
    let hint = "<p class=\"hint\" id=\"frame-hint\">Shortcuts are paused: the document frame has \
the keyboard. Click outside it to use them again.</p>";
    let body = format!(
        "<div class=\"layout\">{}<main><div class=\"topbar\">{}<div class=\"bar\">{}{}</div>\
{hint}</div>{}{}</main></div>",
        sidebar(view),
        breadcrumbs(view),
        tabs(view),
        steps(view),
        problems(view.tab, output),
        tab_body(view, output)
    );
    viewer_page(&view.path, "file", &body)
}
