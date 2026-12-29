use crate::markdown_writer::test_doc::{body_document, run, text_mark, url_mark};
use crate::markdown_writer::{render_markdown_with, MarkdownOptions};
use clarisworks::{Document, Encoding, MarkKind};

fn markdown(doc: &Document, html_inline: bool) -> String {
    let options = MarkdownOptions {
        html_inline,
        guess_headings: false,
        ..MarkdownOptions::default()
    };
    render_markdown_with(doc, Encoding::MacRoman, &options).text
}

fn linked(url: &str) -> String {
    let mut doc = body_document(b"Visit Claris now", Vec::new(), Vec::new());
    doc.marks = vec![url_mark(1, url, 6, 12)];
    markdown(&doc, true)
}

#[test]
fn writes_allowed_urls_as_links() {
    assert_eq!(
        linked("http://www.claris.com"),
        "Visit [Claris](http://www.claris.com) now\n"
    );
    assert_eq!(linked("mailto:a@b.org"), "Visit [Claris](mailto:a@b.org) now\n");
    assert_eq!(
        linked("http://e.org/a_(b)"),
        "Visit [Claris](<http://e.org/a_(b)>) now\n"
    );
}

#[test]
fn refused_urls_stay_plain_text() {
    for url in [
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "page.html",
        "//e.org",
        "http://e.org/<b>",
    ] {
        assert_eq!(linked(url), "Visit Claris now\n", "{url}");
    }
}

#[test]
fn link_text_keeps_faces_and_escapes_markup() {
    let mut doc = body_document(
        b"See <b>[x]</b> here",
        vec![run(0, 0, 12), run(4, 1, 12), run(14, 0, 12)],
        Vec::new(),
    );
    doc.marks = vec![url_mark(1, "https://e.org/", 4, 14)];
    assert_eq!(
        markdown(&doc, false),
        "See [**\\<b>\\[x\\]\\</b>**](https://e.org/) here\n"
    );
}

#[test]
fn bookmarks_and_links_to_them_need_raw_html() {
    let mut doc = body_document(b"Top\rBack to top", Vec::new(), Vec::new());
    doc.marks = vec![
        text_mark(5, b"Top", MarkKind::Bookmark, 0, 1),
        text_mark(6, b"Back", MarkKind::DocumentLink { bookmark: Some(5) }, 4, 15),
    ];
    assert_eq!(markdown(&doc, false), "Top\n\nBack to top\n");
    assert_eq!(
        markdown(&doc, true),
        "<a id=\"bookmark-0\"></a>Top\n\n[Back to top](#bookmark-0)\n"
    );
}

#[test]
fn a_link_over_two_paragraphs_is_a_link_in_each() {
    let mut doc = body_document(b"One\rTwo", Vec::new(), Vec::new());
    doc.marks = vec![url_mark(1, "http://e.org", 0, 7)];
    assert_eq!(
        markdown(&doc, false),
        "[One](http://e.org)\n\n[Two](http://e.org)\n"
    );
}

#[test]
fn white_space_at_the_start_of_a_link_goes_before_it() {
    let mut doc = body_document(b"Visit Claris now", Vec::new(), Vec::new());
    doc.marks = vec![url_mark(1, "http://e.org", 5, 12)];
    assert_eq!(markdown(&doc, false), "Visit [Claris](http://e.org) now\n");
}

#[test]
fn a_bookmark_alone_in_its_paragraph_keeps_its_anchor() {
    let mut doc = body_document(b"\x03\rText", Vec::new(), Vec::new());
    doc.marks = vec![text_mark(5, b"Mark", MarkKind::Bookmark, 0, 1)];
    assert_eq!(markdown(&doc, true), "<a id=\"bookmark-0\"></a>\n\nText\n");
    assert_eq!(markdown(&doc, false), "Text\n");
}
