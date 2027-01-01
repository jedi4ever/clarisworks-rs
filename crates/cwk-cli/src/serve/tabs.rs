//! The body of each tab.

use super::args::ENCODINGS;
use super::convert::{StepOutput, PDF_NAME};
use super::csv_table::csv_table;
use super::file_page::FileView;
use super::html::{esc, href, preformatted};
use super::markdown_preview::markdown_preview;
use std::fmt::Write;

/// Text shown in a `<pre>` is cut here.
const TEXT_LIMIT: usize = 2_000_000;
/// Table rows shown per table.
const MAX_ROWS: usize = 1000;

/// The current tab's content.
#[must_use]
pub fn tab_body(view: &FileView, output: &StepOutput) -> String {
    match view.tab {
        "document" => document_tab(view),
        "text" => text_tab(view, output),
        "tables" => tables_tab(view, output),
        "pictures" => pictures_tab(view, output),
        "pdf" => pdf_tab(view, output),
        "markdown" => markdown_tab(view, output),
        "json" => format!(
            "<p><a href=\"{}\">raw JSON</a></p>{}",
            href("/json", &[("p", &view.path)]),
            preformatted(&output.text, TEXT_LIMIT)
        ),
        _ => preformatted(&output.text, TEXT_LIMIT),
    }
}

/// `#page-N` (the HTML pages' anchors) or `#page=N` (the PDF viewer's) for `?page=N`.
fn page_fragment(view: &FileView, prefix: &str) -> String {
    view.page
        .map_or(String::new(), |page| format!("#page{prefix}{page}"))
}

fn document_tab(view: &FileView) -> String {
    let source = href("/html", &[("p", &view.path), ("enc", view.encoding)]) + &page_fragment(view, "-");
    let download = href(
        "/html",
        &[("p", &view.path), ("enc", view.encoding), ("download", "1")],
    );
    format!(
        "<p class=\"doc-links\">pictures shown at screen size \u{b7} \
<a href=\"{download}\">download HTML</a> (full resolution)</p>\
<iframe class=\"document\" sandbox src=\"{source}\" title=\"document\"></iframe>"
    )
}

fn text_tab(view: &FileView, output: &StepOutput) -> String {
    let mut options = String::new();
    for name in ENCODINGS {
        let selected = if name == view.encoding { " selected" } else { "" };
        let _ = write!(options, "<option value=\"{name}\"{selected}>{name}</option>");
    }
    format!(
        "<form method=\"get\" action=\"/file\"><input type=\"hidden\" name=\"p\" value=\"{}\">\
<input type=\"hidden\" name=\"tab\" value=\"text\"><input type=\"hidden\" name=\"q\" value=\"{}\">\
Encoding <select name=\"enc\">{options}</select> <button type=\"submit\">Show</button></form>{}",
        esc(&view.path),
        esc(&view.query),
        preformatted(&output.text, TEXT_LIMIT)
    )
}

fn asset_link(view: &FileView, step: &str, name: &str) -> String {
    href(
        "/asset",
        &[
            ("p", &view.path),
            ("step", step),
            ("enc", view.encoding),
            ("name", name),
        ],
    )
}

fn tables_tab(view: &FileView, output: &StepOutput) -> String {
    if output.assets.is_empty() {
        return "<p>No tables.</p>".into();
    }
    let mut out = String::new();
    for asset in &output.assets {
        let link = asset_link(view, "tables", &asset.name);
        let text = String::from_utf8_lossy(&asset.bytes);
        let _ = write!(
            out,
            "<h3>{} <small><a href=\"{link}\">download CSV</a></small></h3>{}",
            esc(&asset.name),
            csv_table(&text, MAX_ROWS)
        );
    }
    out
}

fn pictures_tab(view: &FileView, output: &StepOutput) -> String {
    if output.assets.is_empty() {
        return "<p>No pictures.</p>".into();
    }
    let (mut figures, mut others) = (String::new(), String::new());
    for asset in &output.assets {
        let link = asset_link(view, "pictures", &asset.name);
        let (name, note) = (esc(&asset.name), esc(&asset.note));
        if asset.content_type == "image/png" {
            let _ = write!(
                figures,
                "<figure><a href=\"{link}\"><img src=\"{link}\" alt=\"{name}\" loading=\"lazy\"></a>\
<figcaption>{name}<br>{note}</figcaption></figure>"
            );
        } else {
            let _ = write!(
                others,
                "<li><a href=\"{link}\">{name}</a> (download; {note})</li>"
            );
        }
    }
    let others = if others.is_empty() {
        others
    } else {
        format!("<h3>Other files</h3><ul>{others}</ul>")
    };
    format!("<div class=\"grid\">{figures}</div>{others}")
}

fn pdf_tab(view: &FileView, output: &StepOutput) -> String {
    if output.asset(PDF_NAME).is_none() {
        return "<p>No PDF was made.</p>".into();
    }
    let inline = href("/pdf", &[("p", &view.path), ("enc", view.encoding)]);
    let shown = inline.clone() + &page_fragment(view, "=");
    let download = href(
        "/pdf",
        &[("p", &view.path), ("enc", view.encoding), ("download", "1")],
    );
    let office = |format: &str| {
        href(
            "/office",
            &[("p", &view.path), ("enc", view.encoding), ("format", format)],
        )
    };
    let (docx, xlsx) = (office("docx"), office("xlsx"));
    format!(
        "<p><a href=\"{inline}\">open PDF</a> \u{b7} <a href=\"{download}\">download PDF</a> \u{b7} \
<a href=\"{docx}\">download DOCX</a> \u{b7} <a href=\"{xlsx}\">download XLSX</a> (spreadsheets and databases)</p>\
<object class=\"pdf\" type=\"application/pdf\" data=\"{shown}\"><p>This browser does not show PDFs \
inline; <a href=\"{inline}\">open it</a>.</p></object>"
    )
}

/// The Markdown rendered (pictures served from the step's assets), the downloads (`/md`
/// with placeholders, `/mdzip` with the pictures) and the source as escaped text.
fn markdown_tab(view: &FileView, output: &StepOutput) -> String {
    let params = [
        ("p", view.path.as_str()),
        ("enc", view.encoding),
        ("download", "1"),
    ];
    let (download, zip) = (href("/md", &params), href("/mdzip", &params[..2]));
    let picture = |name: &str| {
        let asset = output.asset(name)?;
        asset
            .content_type
            .starts_with("image/")
            // `href` escapes for an attribute (only `&` occurs: values are percent-encoded);
            // the Markdown renderer escapes again, so it gets the plain URL.
            .then(|| asset_link(view, "markdown", name).replace("&amp;", "&"))
    };
    format!(
        "<p><a href=\"{download}\">download Markdown</a> (picture placeholders) \u{b7} \
<a href=\"{zip}\">download .zip</a> (Markdown and full-resolution pictures)</p>\
<article class=\"md-preview\">{}</article><details><summary>Markdown source</summary>{}</details>",
        markdown_preview(&output.text, &picture),
        preformatted(&output.text, TEXT_LIMIT)
    )
}
