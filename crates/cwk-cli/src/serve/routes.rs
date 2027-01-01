//! The routes: every path parameter goes through [`Catalogue::document`] first.

use super::args::encoding_name;
use super::assets::static_asset;
use super::conversions::Conversions;
use super::convert::{Step, PDF_NAME};
use super::file_page::{file_page, step_for, tab_named, tabs_named, FileView};
use super::html::{esc, page};
use super::http::{Request, Response};
use super::index_page::{index_page, matches, IndexView};
use super::layouts::Layouts;
use super::listing::Catalogue;
use super::paths::{percent_encode, query_params};
use std::collections::HashMap;
use std::path::PathBuf;

/// Everything a request needs: the documents, the conversions, the layouts and the default
/// encoding.
pub struct App {
    pub catalogue: Catalogue,
    pub conversions: Conversions,
    /// Laid-out documents for the page grid and the info pane (ADR 0065).
    pub layouts: Layouts,
    pub encoding: &'static str,
}

pub(super) type Params = HashMap<String, String>;

impl App {
    /// Answers one request.
    #[must_use]
    pub fn handle(&self, request: &Request) -> Response {
        let params = query_params(&request.query);
        match request.path.as_str() {
            "/" => self.index(&params),
            "/file" => self.with_document(&params, |path| self.file(&params, &path)),
            "/html" => self.with_document(&params, |path| self.html(&params, &path)),
            "/pdf" => self.with_document(&params, |path| self.pdf(&params, &path)),
            "/office" => self.with_document(&params, |path| self.office(&params, &path)),
            "/json" => self.with_document(&params, |path| self.json(&params, &path)),
            "/text" => self.with_document(&params, |path| self.text(&params, &path)),
            "/md" => self.with_document(&params, |path| self.markdown(&params, &path)),
            "/mdzip" => self.with_document(&params, |path| self.markdown_zip(&params, &path)),
            "/asset" => self.with_document(&params, |path| self.asset(&params, &path)),
            "/page.svg" => self.with_document(&params, |path| self.page_svg(&params, &path)),
            "/info.json" => self.with_document(&params, |path| self.info_json(&params, &path)),
            "/media.json" => self.with_document(&params, |path| self.media_json(&params, &path)),
            path if path.starts_with("/assets/") => static_asset(path),
            _ => Response::status(404),
        }
    }

    fn with_document(&self, params: &Params, route: impl FnOnce(PathBuf) -> Response) -> Response {
        let relative = params.get("p").map_or("", String::as_str);
        self.catalogue
            .document(relative)
            .map_or_else(|| Response::status(404), route)
    }

    pub(super) fn encoding(&self, params: &Params) -> &'static str {
        params
            .get("enc")
            .and_then(|name| encoding_name(name).ok())
            .unwrap_or(self.encoding)
    }

    fn index(&self, params: &Params) -> Response {
        let everything = self.catalogue.documents();
        let query = params.get("q").map_or("", |q| q.trim());
        let total = everything.len();
        let shown: Vec<_> = everything
            .into_iter()
            .filter(|e| matches(&e.path, query))
            .collect();
        let tab = tab_named(params.get("tab").map_or("", String::as_str));
        let view = IndexView {
            query,
            tab: if tab == "document" { "" } else { tab },
            at: params.get("at").map_or("", String::as_str),
            total,
        };
        Response::viewer(index_page(&shown, &view))
    }

    fn file(&self, params: &Params, path: &std::path::Path) -> Response {
        let query = params.get("q").map_or("", |q| q.trim()).to_string();
        let documents: Vec<String> = self
            .catalogue
            .documents()
            .into_iter()
            .map(|entry| entry.path)
            .filter(|p| matches(p, &query))
            .collect();
        let tab = tab_named(params.get("tab").map_or("", String::as_str));
        let encoding = self.encoding(params);
        let contents = self.conversions.get(path, Step::EmptyTabs);
        let view = FileView {
            path: params["p"].clone(),
            tab,
            query,
            encoding,
            page: params.get("page").and_then(|n| n.parse().ok()).filter(|n| *n > 1),
            empty_tabs: if contents.failed {
                Vec::new()
            } else {
                tabs_named(&contents.text)
            },
            ..FileView::default()
        }
        .locate(&documents);
        let output = match step_for(tab, encoding) {
            Some(step) => self.conversions.get(path, step),
            None => std::sync::Arc::default(),
        };
        Response::viewer(file_page(&view, &output))
    }

    fn html(&self, params: &Params, path: &std::path::Path) -> Response {
        let download = params.contains_key("download");
        let encoding = self.encoding(params);
        let step = if download {
            Step::DocumentFull(encoding)
        } else {
            Step::Document(encoding)
        };
        let output = self.conversions.get(path, step);
        let body = if output.failed {
            let detail = esc(&output.problems.join("\n"));
            page(
                "document",
                &format!("<pre class=\"error\">document: failed\n{detail}</pre>"),
            )
        } else {
            output.text.clone()
        };
        let sandboxed = Response::html(body).with_header("Content-Security-Policy", "sandbox");
        if !download || output.failed {
            return sandboxed;
        }
        let name = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
        sandboxed.with_header("Content-Disposition", &disposition(&format!("{name}.html"), true))
    }

    fn pdf(&self, params: &Params, path: &std::path::Path) -> Response {
        let output = self.conversions.get(path, Step::Pdf(self.encoding(params)));
        let Some(pdf) = output.asset(PDF_NAME) else {
            return Response::text(500, &format!("pdf: failed\n{}", output.problems.join("\n")));
        };
        let stem = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
        let name = format!("{stem}.pdf");
        Response::new(200, "application/pdf", pdf.bytes.clone()).with_header(
            "Content-Disposition",
            &disposition(&name, params.contains_key("download")),
        )
    }

    fn asset(&self, params: &Params, path: &std::path::Path) -> Response {
        let Some(step) = self.asset_step(params) else {
            return Response::status(404);
        };
        let output = self.conversions.get(path, step);
        let name = params.get("name").map_or("", String::as_str);
        let Some(asset) = output.asset(name) else {
            return Response::status(404);
        };
        let download = asset.content_type != "image/png";
        Response::new(200, asset.content_type, asset.bytes.clone())
            .with_header("Content-Disposition", &disposition(&asset.name, download))
    }
}

/// `inline` or `attachment` with an RFC 5987 file name (never raw bytes in a header).
pub(super) fn disposition(name: &str, download: bool) -> String {
    let kind = if download { "attachment" } else { "inline" };
    format!("{kind}; filename*=UTF-8''{}", percent_encode(name))
}

#[cfg(test)]
#[path = "routes_test.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "routes_nav_test.rs"]
mod nav_tests;

#[cfg(test)]
#[path = "routes_html_test.rs"]
mod html_tests;

#[cfg(test)]
#[path = "routes_markdown_test.rs"]
mod markdown_tests;

#[cfg(test)]
#[path = "routes_pages_test.rs"]
mod pages_tests;
