//! The Markdown writer uses the document summary for its front matter.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::markdown_writer::{render_markdown_with, FrontMatter, MarkdownOptions};
use support::summary::file_with_summary;

fn with_front_matter() -> MarkdownOptions {
    MarkdownOptions {
        front_matter: Some(FrontMatter {
            title: "file-name".into(),
            source: None,
        }),
        ..MarkdownOptions::default()
    }
}

#[test]
fn front_matter_takes_the_summary_title_and_author() {
    let file = file_with_summary(5, [b"Budget \"98\"", b"", b"", b"Ann", b"", b""]);
    let doc = parse(&file).unwrap();
    let markdown = render_markdown_with(&doc, Encoding::MacRoman, &with_front_matter()).text;
    assert!(
        markdown.starts_with("---\ntitle: \"Budget \\\"98\\\"\"\nauthor: \"Ann\"\n"),
        "{markdown}"
    );
}

#[test]
fn front_matter_falls_back_to_the_given_title() {
    let file = file_with_summary(5, [b"", b"", b"", b"", b"", b""]);
    let doc = parse(&file).unwrap();
    let markdown = render_markdown_with(&doc, Encoding::MacRoman, &with_front_matter()).text;
    assert!(
        markdown.starts_with("---\ntitle: \"file-name\"\nkind:"),
        "{markdown}"
    );
}
