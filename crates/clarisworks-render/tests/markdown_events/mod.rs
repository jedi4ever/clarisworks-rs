//! What a CommonMark + GFM parser (pulldown-cmark) makes of the writer's output: the
//! structure as a compact outline, and the text a reader sees.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// The parser options of GitHub-flavoured Markdown that the writer uses.
#[must_use]
pub fn gfm() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH
}

/// One line per block or inline element (`h1`, `p`, `strong`, `li`, `table`, `img`, …).
#[must_use]
pub fn outline(markdown: &str) -> Vec<String> {
    let mut out = Vec::new();
    for event in Parser::new_ext(markdown, gfm()) {
        let name = match event {
            Event::Start(Tag::Heading { level, .. }) => format!("{level}"),
            Event::Start(Tag::Paragraph) => "p".into(),
            Event::Start(Tag::Strong) => "strong".into(),
            Event::Start(Tag::Emphasis) => "em".into(),
            Event::Start(Tag::Strikethrough) => "del".into(),
            Event::Start(Tag::List(Some(start))) => format!("ol {start}"),
            Event::Start(Tag::List(None)) => "ul".into(),
            Event::End(TagEnd::List(_)) => "/list".into(),
            Event::Start(Tag::Item) => "li".into(),
            Event::Start(Tag::Table(_)) => "table".into(),
            Event::Start(Tag::TableCell) => "td".into(),
            Event::Start(Tag::Image { dest_url, .. }) => format!("img {dest_url}"),
            Event::Start(Tag::FootnoteDefinition(label)) => format!("note {label}"),
            Event::FootnoteReference(label) => format!("ref {label}"),
            Event::Start(Tag::CodeBlock(_)) => "code".into(),
            Event::Start(Tag::BlockQuote(_)) => "quote".into(),
            Event::Html(_) | Event::InlineHtml(_) => "html".into(),
            Event::HardBreak => "br".into(),
            Event::Rule => "hr".into(),
            _ => continue,
        };
        out.push(name);
    }
    out
}

/// The text a reader sees (text and code spans), in order.
#[must_use]
pub fn visible_text(markdown: &str) -> String {
    let mut out = String::new();
    for event in Parser::new_ext(markdown, gfm()) {
        match event {
            Event::Text(text) | Event::Code(text) => out.push_str(&text),
            Event::SoftBreak | Event::HardBreak => out.push('\n'),
            _ => {}
        }
    }
    out
}
