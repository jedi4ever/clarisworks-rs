//! The document summary becomes PDF metadata and HTML `<head>` tags.

use clarisworks_render::internals::metadata::DocumentInfo;
use clarisworks_render::{write_html_with_info, write_pdf_with_info, HtmlImages};

fn info() -> DocumentInfo {
    let mut info = DocumentInfo::default();
    info.title = Some("Budget <1998>".into());
    info.author = Some("Ann".into());
    info.description = Some("Yearly plan".into());
    info.keywords = Some("money, plan".into());
    info
}

#[test]
fn pdf_info_has_title_author_subject_and_keywords() {
    let pdf = write_pdf_with_info(&[], &info()).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    for expected in [
        "/Title",
        "Budget <1998>",
        "/Author",
        "Ann",
        "/Subject",
        "/Keywords",
        "money, plan",
    ] {
        assert!(text.contains(expected), "{expected}");
    }
}

#[test]
fn pdf_without_info_has_no_title() {
    let pdf = write_pdf_with_info(&[], &DocumentInfo::default()).unwrap();
    assert!(!String::from_utf8_lossy(&pdf).contains("/Title"));
}

#[test]
fn html_head_uses_the_title_and_escapes_meta_tags() {
    let html = write_html_with_info(&[], "file-name", &info(), HtmlImages::Original);
    assert!(html.contains("<title>Budget &lt;1998&gt;</title>"));
    assert!(html.contains("<meta name=\"author\" content=\"Ann\">"));
    assert!(html.contains("<meta name=\"description\" content=\"Yearly plan\">"));
    assert!(html.contains("<meta name=\"keywords\" content=\"money, plan\">"));
}

#[test]
fn html_without_a_title_falls_back_to_the_given_one() {
    let html = write_html_with_info(&[], "file-name", &DocumentInfo::default(), HtmlImages::Original);
    assert!(html.contains("<title>file-name</title>"));
    assert!(!html.contains("name=\"author\""));
}
