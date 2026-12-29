//! The navigation of the file page: the folder sidebar, the breadcrumbs, and the bar with
//! previous/next (`rel` links the script follows), the positions and the way back.

use super::file_view::{folder_of, FileView};
use super::html::{esc, href};
use std::fmt::Write;

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The index, opened at `at` (a file or folder) and scrolled to it.
fn index_link(view: &FileView, at: &str) -> String {
    let tab = if view.tab == "document" { "" } else { view.tab };
    let link = href("/", &[("at", at), ("q", &view.query), ("tab", tab)]);
    if at.is_empty() {
        link
    } else {
        format!("{link}#current")
    }
}

/// The documents of this folder, the current one marked `aria-current`.
#[must_use]
pub fn sidebar(view: &FileView) -> String {
    let folder = folder_of(&view.path);
    let title = if folder.is_empty() {
        "top level"
    } else {
        name_of(folder)
    };
    let mut out = format!(
        "<nav class=\"sidebar\" aria-label=\"documents in this folder\"><p><a href=\"{}\">{}/</a>\
<span class=\"meta\">{} files</span></p><ol>",
        index_link(view, folder),
        esc(title),
        view.folder.len()
    );
    for path in &view.folder {
        let current = if *path == view.path {
            " aria-current=\"page\""
        } else {
            ""
        };
        let link = href("/file", &[("p", path), ("tab", view.tab), ("q", &view.query)]);
        let _ = write!(
            out,
            "<li><a{current} href=\"{link}\">{}</a></li>",
            esc(name_of(path))
        );
    }
    out.push_str("</ol></nav>");
    out
}

/// Root / folder / ... / file, each folder a link to the index opened there.
#[must_use]
pub fn breadcrumbs(view: &FileView) -> String {
    let separator = "<span class=\"sep\">/</span>";
    let mut out = format!(
        "<nav class=\"crumbs\" aria-label=\"path\"><a href=\"{}\">documents</a>",
        index_link(view, "")
    );
    let mut folder = String::new();
    let parts: Vec<&str> = view.path.split('/').collect();
    let (file, folders) = parts.split_last().unwrap_or((&"", &[]));
    for part in folders {
        if !folder.is_empty() {
            folder.push('/');
        }
        folder.push_str(part);
        let _ = write!(
            out,
            "{separator}<a href=\"{}\">{}</a>",
            index_link(view, &folder),
            esc(part)
        );
    }
    let _ = write!(
        out,
        "{separator}<span aria-current=\"page\">{}</span></nav>",
        esc(file)
    );
    out
}

/// Back to the index, previous, the positions, next, and the shortcut help.
#[must_use]
pub fn steps(view: &FileView) -> String {
    let link = |target: &Option<String>, rel: &str, label: &str| match target {
        None => format!("<span class=\"meta\">{label}</span>"),
        Some(target) => format!(
            "<a rel=\"{rel}\" data-nav=\"{rel}\" href=\"{}\" title=\"{}\">{label}</a>",
            href("/file", &[("p", target), ("tab", view.tab), ("q", &view.query)]),
            esc(target)
        ),
    };
    let mut position = String::new();
    if let Some((n, total)) = view.folder_position() {
        let _ = write!(position, "{n} / {total} in folder");
    }
    if let Some((n, total)) = view.position {
        let scope = if view.query.is_empty() { "all" } else { "found" };
        let _ = write!(position, " \u{b7} {n} / {total} {scope}");
    }
    format!(
        "<nav class=\"steps\"><a data-nav=\"up\" href=\"{}\" title=\"back to the index (u)\">\
\u{2191} index</a>{}<span class=\"pos\">{position}</span>{}\
<a href=\"#help\" title=\"keyboard shortcuts\"><kbd>?</kbd> keys</a></nav>",
        index_link(view, &view.path),
        link(&view.previous, "prev", "\u{2190} previous"),
        link(&view.following, "next", "next \u{2192}")
    )
}
