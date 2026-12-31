//! Marks and Markdown picture placement on the public sample corpus (`make corpus`; skipped
//! without it): the mark counts of `docs/format/marks.md`, the web page stationery's links in
//! every writer, and a page-anchored picture placed among the paragraphs.

use clarisworks::{parse, Document, Encoding, MarkAnchor, MarkKind};
use clarisworks_render::internals::markdown_writer::{render_markdown_with, MarkdownOptions};
use std::path::PathBuf;

fn corpus() -> PathBuf {
    std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("../../corpus/files")
}

fn stationery(name: &str) -> Option<Document> {
    let path = corpus()
        .join("infinite-mac")
        .join(format!("ClarisWorks Stationery__{name}"));
    Some(parse(&std::fs::read(path).ok()?).unwrap())
}

#[test]
fn the_corpus_holds_the_documented_marks() {
    let Ok(sources) = std::fs::read_dir(corpus()) else {
        return;
    };
    let (mut files, mut bookmarks, mut urls, mut links, mut in_document) = (0, 0, 0, 0, 0);
    for file in sources
        .flatten()
        .flat_map(|s| std::fs::read_dir(s.path()).into_iter().flatten().flatten())
    {
        let Ok(doc) = parse(&std::fs::read(file.path()).unwrap()) else {
            continue;
        };
        files += usize::from(!doc.marks.is_empty());
        for mark in &doc.marks {
            match mark.kind {
                MarkKind::Bookmark => bookmarks += 1,
                MarkKind::Url { .. } => urls += 1,
                MarkKind::DocumentLink { bookmark } => {
                    links += 1;
                    in_document += usize::from(bookmark.is_some());
                }
            }
            if let MarkAnchor::Text { zone_id, end, .. } = mark.anchor {
                let frame = doc
                    .text_frames
                    .iter()
                    .find(|f| f.zone_id == zone_id)
                    .expect("anchor zone");
                assert!(end as usize <= frame.text.len());
            }
        }
    }
    assert_eq!(
        (files, bookmarks, urls, links, in_document),
        (49, 53, 24, 361, 54)
    );
}

#[test]
fn the_web_page_links_in_markdown_html_and_pdf() {
    let Some(doc) = stationery("Business Classic Web Page") else {
        return;
    };
    let options = MarkdownOptions::default().html_inline(true);
    let markdown = render_markdown_with(&doc, Encoding::MacRoman, &options).text;
    assert_eq!(
        markdown.matches("](http://www.claris.com)").count(),
        2,
        "{markdown}"
    );
    assert_eq!(markdown.matches("](#bookmark-").count(), 5);
    assert_eq!(markdown.matches("<a id=\"bookmark-").count(), 5);
    let html = clarisworks_render::render_html(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(
        html.matches("<a href=\"#bookmark-").count(),
        6,
        "one link spans two segments"
    );
    let pdf = clarisworks_render::render_pdf(&doc, Encoding::MacRoman).unwrap();
    let pdf = lopdf::Document::load_mem(&pdf).unwrap();
    let annotations: usize = pdf
        .get_pages()
        .values()
        .map(|&page| pdf.get_page_annotations(page).unwrap_or_default().len())
        .sum();
    // One annotation per line a link covers: with its picture lines drawn (ADR 0062) one of
    // the bookmark links runs over two lines, as in the HTML.
    assert_eq!(
        annotations, 8,
        "two URL links and five links to bookmarks, one on two lines"
    );
}

#[test]
fn a_page_anchored_picture_sits_between_the_paragraphs_around_it() {
    let Some(doc) = stationery("Lab Report") else {
        return;
    };
    let markdown = render_markdown_with(&doc, Encoding::MacRoman, &MarkdownOptions::default()).text;
    let at = |needle: &str| {
        markdown
            .find(needle)
            .unwrap_or_else(|| panic!("{needle} in {markdown}"))
    };
    assert!(at("Write a conclusion.") < at("\\[picture 1\\]"));
    assert!(at("\\[picture 1\\]") < at("# Materials:"));
}
