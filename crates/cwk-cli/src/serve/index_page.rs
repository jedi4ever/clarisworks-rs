//! The index page: a search box and a folder tree of the documents under the root.

use super::html::{esc, href, page};
use super::listing::Entry;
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

fn render_tree(node: &Folder<'_>, query: &str, open_all: bool, out: &mut String) {
    out.push_str("<ul class=\"tree\">");
    let mut names: Vec<&String> = node.folders.keys().collect();
    names.sort_by_key(|name| name.to_lowercase());
    for name in names {
        let child = &node.folders[name];
        let opened = if open_all { " open" } else { "" };
        let _ = write!(
            out,
            "<li><details{opened}><summary>{}/<span class=\"meta\">{} files</span></summary>",
            esc(name),
            child.count()
        );
        render_tree(child, query, open_all, out);
        out.push_str("</details></li>");
    }
    for entry in &node.files {
        let name = entry.path.rsplit('/').next().unwrap_or(&entry.path);
        let link = href("/file", &[("p", &entry.path), ("q", query)]);
        let _ = write!(
            out,
            "<li><a href=\"{link}\">{}</a><span class=\"meta\">{}</span></li>",
            esc(name),
            esc(&entry.label)
        );
    }
    out.push_str("</ul>");
}

/// The index: `shown` (already filtered by `query`) out of `total` documents.
#[must_use]
pub fn index_page(shown: &[Entry], total: usize, query: &str) -> String {
    let search = format!(
        "<form class=\"search\" method=\"get\" action=\"/\"><input type=\"search\" name=\"q\" \
value=\"{}\" placeholder=\"Search file names\" autofocus> <button type=\"submit\">Search</button></form>",
        esc(query)
    );
    let counts = if query.is_empty() {
        format!("{total} documents")
    } else {
        format!("{} of {total} documents", shown.len())
    };
    let mut body = format!("<header><h1>cwk serve</h1>{search}</header><p class=\"meta\">{counts}</p>");
    if shown.is_empty() {
        body.push_str("<p>No documents.</p>");
    } else {
        let open_all = !query.is_empty() || total <= OPEN_ALL_UP_TO;
        render_tree(&build_tree(shown), query, open_all, &mut body);
    }
    page("Documents", &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> Entry {
        Entry {
            path: path.into(),
            label: "AppleWorks6 \u{b7} Drawing".into(),
        }
    }

    #[test]
    fn search_needs_every_word() {
        assert!(matches("Letters/Big Letter.cwk", "letter big"));
        assert!(!matches("Letters/Big Letter.cwk", "letter small"));
        assert!(matches("anything", "  "));
    }

    #[test]
    fn tree_counts_files_and_escapes_names() {
        let entries = [entry("a/<b>.cwk"), entry("a/c/d.cwk"), entry("top.cwk")];
        let html = index_page(&entries, 3, "");
        assert!(html.contains("a/<span class=\"meta\">2 files</span>"), "{html}");
        assert!(html.contains("&lt;b&gt;.cwk</a>"));
        assert!(!html.contains("<b>.cwk"));
        assert!(html.contains("href=\"/file?p=a%2F%3Cb%3E.cwk\""));
        assert!(html.contains("3 documents"));
    }

    #[test]
    fn query_is_escaped_and_kept_in_links() {
        let html = index_page(&[entry("x.cwk")], 9, "\"><script>");
        assert!(html.contains("value=\"&quot;&gt;&lt;script&gt;\""));
        assert!(!html.contains("<script>"));
        assert!(html.contains("1 of 9 documents"));
        assert!(html.contains("q=%22%3E%3Cscript%3E"));
    }
}
