//! Navigation and script policy of the viewer pages (docs/viewer.md, ADR 0022).

use super::tests::{fixture, get, letter, LETTER};
use super::*;
use crate::serve::assets::APP_JS;

fn written(response: &Response) -> String {
    let mut out = Vec::new();
    response.write_to(&mut out, true).unwrap();
    String::from_utf8(out).unwrap()
}

fn policy(response: &Response) -> String {
    let head = written(response);
    let line = head
        .lines()
        .find(|line| line.starts_with("Content-Security-Policy: "))
        .unwrap();
    line.to_string()
}

#[test]
fn only_viewer_pages_may_run_the_own_script() {
    let (_root, app) = fixture("nav-csp");
    let file = format!("/file?{LETTER}&tab=info");
    for (target, scripts) in [("/", 1), ("/?q=budget", 1), (file.as_str(), 2)] {
        let (_, body, response) = get(&app, target);
        assert!(
            policy(&response).contains("script-src 'self'; connect-src 'self';"),
            "{target}"
        );
        assert_eq!(body.matches("<script").count(), scripts, "{target}");
        assert!(body.contains("<script src=\"/assets/app.js\" defer></script>"));
    }
    for target in [
        format!("/html?{LETTER}"),
        "/html?p=broken.cwk".into(),
        format!("/json?{LETTER}"),
        format!("/pdf?{LETTER}"),
        format!("/page.svg?{LETTER}&n=1"),
        format!("/info.json?{LETTER}"),
        format!("/media.json?{LETTER}"),
        "/nothing".into(),
    ] {
        let (_, body, response) = get(&app, &target);
        let head = written(&response);
        assert!(!head.contains("script-src"), "{target}: {head}");
        assert!(!body.contains("<script"), "{target}");
    }
    let (_, _, html) = get(&app, &format!("/html?{LETTER}"));
    assert!(written(&html).contains("Content-Security-Policy: sandbox\r\n"));
}

#[test]
fn the_script_is_served_as_javascript_and_never_sniffed() {
    let (_root, app) = fixture("nav-script");
    let (status, body, response) = get(&app, "/assets/app.js");
    assert_eq!(status, 200);
    assert_eq!(response.content_type, "text/javascript; charset=utf-8");
    assert_eq!(body, APP_JS);
    let head = written(&response);
    assert!(head.contains("X-Content-Type-Options: nosniff\r\n"));
    assert!(head.contains("Content-Security-Policy: default-src 'none'"));
    assert_eq!(get(&app, "/assets/other.js").0, 404);
    assert_eq!(get(&app, "/assets/app.js?p=x").0, 200);
}

#[test]
fn file_page_has_sidebar_breadcrumbs_and_positions() {
    let (root, app) = fixture("nav-sidebar");
    root.file("Letters/a\"'<b>&.cwk", &letter(b"hostile"));
    let (_, body, _) = get(&app, &format!("/file?{LETTER}&tab=info"));
    assert!(body.contains("<nav class=\"sidebar\""), "{body}");
    assert!(body.contains("a&quot;&#x27;&lt;b&gt;&amp;.cwk</a>"), "{body}");
    assert!(!body.contains("<b>&"));
    assert!(
        body.contains("aria-current=\"page\" href=\"/file?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;tab=info\"")
    );
    assert!(body.contains("2 / 2 in folder"), "{body}");
    assert!(body.contains("3 / 4"), "{body}");
    assert!(body.contains("<a href=\"/?at=Letters&amp;tab=info#current\">Letters</a>"));
    assert!(body.contains("<span aria-current=\"page\">Hello &lt;you&gt;.cwk</span>"));
    assert!(
        body.contains("data-nav=\"up\" href=\"/?at=Letters%2FHello%20%3Cyou%3E.cwk&amp;tab=info#current\"")
    );
}

#[test]
fn previous_and_next_keep_the_tab_and_the_search() {
    let (_root, app) = fixture("nav-steps");
    let (_, body, _) = get(&app, &format!("/file?{LETTER}&tab=pictures&q=e"));
    assert!(
        body.contains("rel=\"prev\" data-nav=\"prev\" href=\"/file?p=broken.cwk&amp;tab=pictures&amp;q=e\""),
        "{body}"
    );
    assert!(body.contains(
        "rel=\"next\" data-nav=\"next\" href=\"/file?p=Sheets%2FBudget&amp;tab=pictures&amp;q=e\""
    ));
    let (_, last, _) = get(&app, "/file?p=Sheets%2FBudget&tab=json");
    assert!(!last.contains("rel=\"next\""));
}

#[test]
fn empty_tabs_are_disabled() {
    let (_root, app) = fixture("nav-disabled");
    let (_, letter, _) = get(&app, &format!("/file?{LETTER}"));
    assert!(letter.contains("<span class=\"tab disabled\" aria-disabled=\"true\" data-tab=\"4\" title=\"no tables in this document\">tables</span>"), "{letter}");
    assert!(letter.contains(
        "data-tab=\"5\" data-tab-name=\"pictures\" href=\"/file?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;tab=pictures\">pictures</a>"
    ));
    let (_, sheet, _) = get(&app, "/file?p=Sheets%2FBudget");
    assert!(sheet.contains(
        "data-tab=\"4\" data-tab-name=\"tables\" href=\"/file?p=Sheets%2FBudget&amp;tab=tables\">tables</a>"
    ));
    assert!(sheet.contains("title=\"no pictures in this document\">pictures</span>"));
    let (_, broken, _) = get(&app, "/file?p=broken.cwk");
    assert!(
        !broken.contains("tab disabled"),
        "unknown contents disable nothing"
    );
}

#[test]
fn index_opens_and_marks_the_file_it_returns_to() {
    let (_root, app) = fixture("nav-index");
    let (_, body, _) = get(&app, "/?at=Letters%2FHello%20%3Cyou%3E.cwk&tab=info");
    assert!(body.contains("<details open data-folder=\"Letters\">"), "{body}");
    assert!(
        body.contains("<details open data-folder=\"Sheets\">"),
        "few files: all open"
    );
    assert!(body
        .contains("<li class=\"file selected\" id=\"current\" data-path=\"Letters/Hello &lt;you&gt;.cwk\">"));
    assert!(body.contains("href=\"/file?p=Sheets%2FBudget&amp;tab=info\""));
    let (_, folder, _) = get(&app, "/?at=Sheets&tab=bogus");
    assert!(folder.contains("<details open id=\"current\" data-folder=\"Sheets\">"));
    assert!(folder.contains("href=\"/file?p=Sheets%2FBudget\""));
}
