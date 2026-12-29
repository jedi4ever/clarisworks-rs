//! `/md`: the document as Markdown (`text/markdown`), for the markdown tab's download link.

use super::convert::Step;
use super::http::Response;
use super::routes::{disposition, App, Params};

impl App {
    /// The Markdown as `text/markdown` (the default policy for non-HTML responses applies).
    pub(super) fn markdown(&self, params: &Params, path: &std::path::Path) -> Response {
        let output = self.conversions.get(path, Step::Markdown(self.encoding(params)));
        if output.failed {
            return Response::text(500, &format!("markdown: failed\n{}", output.problems.join("\n")));
        }
        let stem = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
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
}
