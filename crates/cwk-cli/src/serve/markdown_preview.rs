//! The markdown tab's preview (ADR 0028): the Markdown rendered to HTML on the server
//! (pulldown-cmark), made safe for the viewer page. The document is untrusted, so raw HTML
//! in the Markdown is shown as text, links are kept only to `http`, `https` and `mailto`
//! URLs (with `rel="noopener noreferrer"`), and images only when `picture` resolves their
//! `pictures/<file>` path to a URL of this server; other links and images keep their text.

use super::html::esc;
use super::markdown_bundle::PICTURE_FOLDER;
use clarisworks_render::links::safe_url;
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};

/// `markdown` as safe HTML; `picture` maps a file name in the pictures folder to its URL.
#[must_use]
pub fn markdown_preview(markdown: &str, picture: &dyn Fn(&str) -> Option<String>) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH;
    let mut kept_links: Vec<bool> = Vec::new();
    let mut kept_images: Vec<bool> = Vec::new();
    let events = Parser::new_ext(markdown, options).filter_map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
        Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) => None,
        Event::Start(Tag::Link { dest_url, .. }) => {
            let url = safe_url(&dest_url);
            kept_links.push(url.is_some());
            url.map(|url| {
                let tag = format!("<a href=\"{}\" rel=\"noopener noreferrer\">", esc(&url));
                Event::InlineHtml(CowStr::from(tag))
            })
        }
        Event::End(TagEnd::Link) => {
            (kept_links.pop() == Some(true)).then(|| Event::InlineHtml("</a>".into()))
        }
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let file = dest_url
                .strip_prefix(PICTURE_FOLDER)
                .map(|f| f.replace("%25", "%"));
            let source = file.as_deref().and_then(picture);
            kept_images.push(source.is_some());
            source.map(|source| {
                Event::Start(Tag::Image {
                    link_type,
                    dest_url: source.into(),
                    title,
                    id,
                })
            })
        }
        Event::End(TagEnd::Image) => (kept_images.pop() == Some(true)).then_some(Event::End(TagEnd::Image)),
        other => Some(other),
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

#[cfg(test)]
#[path = "markdown_preview_test.rs"]
mod tests;
