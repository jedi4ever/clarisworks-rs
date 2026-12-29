//! `/md`: the document as Markdown (`text/markdown`), for the markdown tab's download link;
//! `/mdzip`: the Markdown with its full-resolution pictures as a `.zip` (ADR 0028).

use super::convert::Step;
use super::http::Response;
use super::markdown_bundle::markdown_zip;
use super::routes::{disposition, App, Params};

fn stem_of(path: &std::path::Path) -> String {
    path.file_stem()
        .map_or("document".into(), |s| s.to_string_lossy().into_owned())
}

impl App {
    /// The Markdown as `text/markdown` (the default policy for non-HTML responses applies).
    pub(super) fn markdown(&self, params: &Params, path: &std::path::Path) -> Response {
        let output = self.conversions.get(path, Step::Markdown(self.encoding(params)));
        if output.failed {
            return Response::text(500, &format!("markdown: failed\n{}", output.problems.join("\n")));
        }
        let stem = stem_of(path);
        Response::new(
            200,
            "text/markdown; charset=utf-8",
            output.text.clone().into_bytes(),
        )
        .with_header(
            "Content-Disposition",
            &disposition(&format!("{stem}.md"), params.contains_key("download")),
        )
    }

    /// `<stem>.md` and `pictures/` as an `application/zip` attachment.
    pub(super) fn markdown_zip(&self, params: &Params, path: &std::path::Path) -> Response {
        let output = self
            .conversions
            .get(path, Step::MarkdownBundle(self.encoding(params)));
        if output.failed {
            return Response::text(500, &format!("markdown: failed\n{}", output.problems.join("\n")));
        }
        let stem = stem_of(path);
        let Some(zip) = markdown_zip(&output, &stem) else {
            return Response::text(500, "markdown: too large for a ZIP archive");
        };
        Response::new(200, "application/zip", zip)
            .with_header("Content-Disposition", &disposition(&format!("{stem}.zip"), true))
    }

    /// The step behind `/asset?step=…`: pictures, tables, or the Markdown's pictures.
    pub(super) fn asset_step(&self, params: &Params) -> Option<Step> {
        match params.get("step").map(String::as_str) {
            Some("pictures") => Some(Step::Pictures),
            Some("tables") => Some(Step::Tables(self.encoding(params))),
            Some("markdown") => Some(Step::MarkdownBundle(self.encoding(params))),
            _ => None,
        }
    }
}
