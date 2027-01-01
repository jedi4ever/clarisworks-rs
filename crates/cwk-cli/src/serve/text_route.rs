//! `/text?p=…&enc=…[&download=1]`: the document's text (`cwk text`) as `text/plain`, for
//! the download menu's "plain text" entry.

use super::convert::Step;
use super::http::Response;
use super::routes::{disposition, App, Params};

impl App {
    /// The text in the chosen encoding; an attachment `<stem>.txt` with `download`.
    pub(super) fn text(&self, params: &Params, path: &std::path::Path) -> Response {
        let output = self.conversions.get(path, Step::Text(self.encoding(params)));
        if output.failed {
            return Response::text(500, &format!("text: failed\n{}", output.problems.join("\n")));
        }
        let stem = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
        Response::new(200, "text/plain; charset=utf-8", output.text.clone().into_bytes()).with_header(
            "Content-Disposition",
            &disposition(&format!("{stem}.txt"), params.contains_key("download")),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::serve::http::Response;
    use crate::serve::routes::tests::{fixture, get, LETTER};

    fn disposition(response: &Response) -> Option<String> {
        (response.headers.iter())
            .find(|(k, _)| k == "Content-Disposition")
            .map(|(_, v)| v.clone())
    }

    #[test]
    fn text_and_json_download_as_attachments() {
        let (_root, app) = fixture("text-route");
        let (status, body, text) = get(&app, &format!("/text?{LETTER}&download=1"));
        assert_eq!(status, 200);
        assert!(body.contains("Hello <world> & friends"), "{body}");
        assert_eq!(text.content_type, "text/plain; charset=utf-8");
        assert_eq!(
            disposition(&text).as_deref(),
            Some("attachment; filename*=UTF-8''Hello%20%3Cyou%3E.txt")
        );
        let (_, _, inline) = get(&app, &format!("/text?{LETTER}"));
        assert!(disposition(&inline).unwrap().starts_with("inline;"));
        let (status, _, json) = get(&app, &format!("/json?{LETTER}&download=1"));
        assert_eq!(status, 200);
        assert_eq!(
            disposition(&json).as_deref(),
            Some("attachment; filename*=UTF-8''Hello%20%3Cyou%3E.json")
        );
        assert!(disposition(&get(&app, &format!("/json?{LETTER}")).2).is_none());
        assert_eq!(get(&app, "/text?p=nope.cwk").0, 404);
    }
}
