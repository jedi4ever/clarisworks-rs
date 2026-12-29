//! The index page: a search box and a folder tree of the documents under the root. `at`
//! (a file or folder path) opens the folders down to it and marks it `id="current"`, so the
//! file page's "back to the index" link lands on the file it came from.

use super::html::{esc, href};
use super::listing::Entry;
use super::viewer_frame::viewer_page;
use std::collections::BTreeMap;
use std::fmt::Write;

/// Folders open by default when there are at most this many documents.
const OPEN_ALL_UP_TO: usize = 50;

/// True when every whitespace-separated word of `query` occurs in `path` (case-insensitive).
#[must_use]
pub fn matches(path: &str, query: &str) -> bool {
    let lowered = path.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| lowered.contains(word))
}

/// What the index shows besides the documents.
#[derive(Debug, Clone, Copy, Default)]
pub struct IndexView<'a> {
    /// The search (already applied to the documents shown).
    pub query: &'a str,
    /// The tab file links open (empty: the default tab).
    pub tab: &'a str,
    /// The file or folder to open and mark (empty: none).
    pub at: &'a str,
    /// Documents under the root, before the search.
    pub total: usize,
}

#[derive(Default)]
struct Folder<'a> {
    files: Vec<&'a Entry>,
    folders: BTreeMap<String, Folder<'a>>,
}

impl Folder<'_> {
    fn count(&self) -> usize {
        self.files.len() + self.folders.values().map(Folder::count).sum::<usize>()
    }
}

fn build_tree(entries: &[Entry]) -> Folder<'_> {
    let mut root = Folder::default();
    for entry in entries {
        let mut node = &mut root;
        let mut parts: Vec<&str> = entry.path.split('/').collect();
        parts.pop();
        for folder in parts {
            node = node.folders.entry(folder.to_string()).or_default();
        }
        node.files.push(entry);
    }
    root
}

fn render_tree(node: &Folder<'_>, prefix: &str, view: &IndexView<'_>, open_all: bool, out: &mut String) {
    out.push_str("<ul class=\"tree\">");
    let mut names: Vec<&String> = node.folders.keys().collect();
    names.sort_by_key(|name| name.to_lowercase());
    for name in names {
        let child = &node.folders[name];
        let count = child.count();
        let path = format!("{prefix}{name}");
        let on_way = view.at == path || view.at.starts_with(&format!("{path}/"));
        let opened = if open_all || on_way { " open" } else { "" };
        let id = if view.at == path { " id=\"current\"" } else { "" };
        let _ = write!(
            out,
            "<li><details{opened}{id} data-folder=\"{}\"><summary>{}/<span class=\"meta\" \
data-count=\"{count}\">{count} files</span></summary>",
            esc(&path),
            esc(name),
        );
        render_tree(child, &format!("{path}/"), view, open_all, out);
        out.push_str("</details></li>");
    }
    for entry in &node.files {
        let name = entry.path.rsplit('/').next().unwrap_or(&entry.path);
        let link = href(
            "/file",
            &[("p", &entry.path), ("tab", view.tab), ("q", view.query)],
        );
        let mark = if view.at == entry.path {
            " selected\" id=\"current"
        } else {
            ""
        };
        let _ = write!(
            out,
            "<li class=\"file{mark}\" data-path=\"{}\"><a href=\"{link}\">{}</a><span class=\"meta\">\
{}</span></li>",
            esc(&entry.path),
            esc(name),
            esc(&entry.label)
        );
    }
    out.push_str("</ul>");
}

/// The index of `shown` (already filtered by `view.query`).
#[must_use]
pub fn index_page(shown: &[Entry], view: &IndexView<'_>) -> String {
    let tab = if view.tab.is_empty() {
        String::new()
    } else {
        format!("<input type=\"hidden\" name=\"tab\" value=\"{}\">", esc(view.tab))
    };
    let search = format!(
        "<form class=\"search\" method=\"get\" action=\"/\"><input type=\"search\" id=\"q\" name=\"q\" \
value=\"{}\" placeholder=\"Search file names\" aria-label=\"Search file names\">{tab} \
<button type=\"submit\">Search</button></form><a href=\"#help\" title=\"keyboard shortcuts\">\
<kbd>?</kbd> keys</a>",
        esc(view.query)
    );
    let total = view.total;
    let counts = if view.query.is_empty() {
        format!("{total} documents")
    } else {
        format!("{} of {total} documents", shown.len())
    };
    let mut body = format!(
        "<header><h1><a href=\"/\">cwk serve</a></h1>{search}</header>\
<p class=\"meta\" id=\"count\" data-total=\"{total}\">{counts}</p>"
    );
    if shown.is_empty() {
        body.push_str("<p>No documents.</p>");
    } else {
        let open_all = !view.query.is_empty() || total <= OPEN_ALL_UP_TO;
        render_tree(&build_tree(shown), "", view, open_all, &mut body);
    }
    viewer_page("Documents", "index", &body)
}

#[cfg(test)]
#[path = "index_page_test.rs"]
mod tests;
