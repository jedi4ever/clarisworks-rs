//! The file page's download menu: one "download ▾" control in the top bar on every tab,
//! listing every export (`web/src/lib/download-menu.js` drives it, as in the web viewer).
//! It is a `<details>` of plain links, so it works without the script; the formats, labels
//! and order are the web viewer's (`DOWNLOADS` there, checked by a test here).

use super::file_view::FileView;
use super::html::href;
use std::fmt::Write;

/// Every export, in menu order: id, label and file extension.
pub const DOWNLOADS: [(&str, &str, &str); 7] = [
    ("pdf", "PDF", "pdf"),
    ("docx", "Word", "docx"),
    ("xlsx", "Excel", "xlsx"),
    ("html", "HTML", "html"),
    ("markdown", "Markdown", "md"),
    ("text", "plain text", "txt"),
    ("json", "JSON", "json"),
];

/// Why Excel is greyed out for a document without tables (the web viewer's `NO_TABLES`).
pub const NO_TABLES: &str = "Excel export needs a spreadsheet or database; this document has none";

/// The download route of export `id` for the document on the page.
fn link(view: &FileView, id: &str) -> String {
    let (path, enc, download) = (
        ("p", view.path.as_str()),
        ("enc", view.encoding),
        ("download", "1"),
    );
    match id {
        "pdf" => href("/pdf", &[path, enc, download]),
        "docx" | "xlsx" => href("/office", &[path, enc, ("format", id)]),
        "html" => href("/html", &[path, enc, download]),
        "markdown" => href("/md", &[path, enc, download]),
        "text" => href("/text", &[path, enc, download]),
        _ => href("/json", &[path, download]),
    }
}

/// The menu for `view`: Excel disabled (with the reason) when the document has no tables.
#[must_use]
pub fn download_menu(view: &FileView) -> String {
    let no_tables = view.empty_tabs.contains(&"tables");
    let mut items = String::new();
    for (id, label, ext) in DOWNLOADS {
        if id == "xlsx" && no_tables {
            let _ = write!(
                items,
                "<li><span data-download=\"{id}\" aria-disabled=\"true\" tabindex=\"-1\" \
title=\"{NO_TABLES}\">{label} (.{ext}) <span class=\"why\">no tables</span></span></li>"
            );
        } else {
            let _ = write!(
                items,
                "<li><a data-download=\"{id}\" href=\"{}\" download>{label} (.{ext})</a></li>",
                link(view, id)
            );
        }
    }
    format!(
        "<details id=\"downloads\" class=\"downloads\"><summary title=\"save as PDF, Word, Excel, \
HTML, Markdown, text or JSON (d)\">download \u{25be} <kbd>d</kbd></summary>\
<ul class=\"menu\" aria-label=\"download as\">{items}</ul></details>"
    )
}

#[cfg(test)]
#[path = "download_menu_test.rs"]
mod tests;
