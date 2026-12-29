//! The markdown tab's preview: the Markdown as HTML, made safe for the viewer page with the
//! policy of `cwk serve` (ADR 0028): raw HTML is shown as text, links survive only as
//! `http`, `https` and `mailto` URLs (`clarisworks_render::links::safe_url`, written with
//! `rel="noopener noreferrer"`). Images are dropped (their text stays): the Markdown only
//! has picture placeholders, and the page must not load anything from the network.

use clarisworks_render::links::safe_url;
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};

/// `markdown` as safe HTML.
#[must_use]
pub fn markdown_preview(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH;
    let mut kept_links: Vec<bool> = Vec::new();
    let events = Parser::new_ext(markdown, options).filter_map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
        Event::Start(Tag::HtmlBlock | Tag::Image { .. }) | Event::End(TagEnd::HtmlBlock | TagEnd::Image) => {
            None
        }
        Event::Start(Tag::Link { dest_url, .. }) => {
            let url = safe_url(&dest_url);
            kept_links.push(url.is_some());
            url.map(|url| {
                let tag = format!("<a href=\"{}\" rel=\"noopener noreferrer\">", attribute(&url));
                Event::InlineHtml(CowStr::from(tag))
            })
        }
        Event::End(TagEnd::Link) => {
            (kept_links.pop() == Some(true)).then(|| Event::InlineHtml("</a>".into()))
        }
        other => Some(other),
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// `&`, `<`, `>` and `"` escaped for a double-quoted attribute.
fn attribute(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::markdown_preview;

    #[test]
    fn raw_html_never_becomes_markup() {
        for raw in [
            "<script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "text <b onclick=\"x\">bold</b>",
            "<!-- c --><style>body{}</style>",
        ] {
            let html = markdown_preview(raw);
            for tag in ["<script", "<img", "<b ", "<style", "<!--"] {
                assert!(!html.contains(tag), "{raw} gave {html}");
            }
        }
    }

    #[test]
    fn only_web_and_mail_links_are_kept_and_images_keep_their_text() {
        let html = markdown_preview(
            "[a](http://e.org/?a=1&b=2) [b](mailto:m@e.org) [c](javascript:alert(1)) \
             [d](data:text/html,x) [e](file:///etc/passwd) [f](x.html) ![g](http://e.org/t.png)",
        );
        assert!(html.contains("<a href=\"http://e.org/?a=1&amp;b=2\" rel=\"noopener noreferrer\">a</a>"));
        assert_eq!(html.matches("<a ").count(), 2, "{html}");
        assert!(!html.contains("<img") && html.contains('g'), "{html}");
        for gone in ["javascript", "data:", "file:", "x.html"] {
            assert!(!html.contains(gone), "{gone} in {html}");
        }
    }
}
