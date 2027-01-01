//! The document HTML: shrunk pictures on screen, full resolution for the download.

use super::tests::{fixture, get, LETTER};

#[test]
fn the_screen_document_is_sandboxed_and_inline() {
    let (_root, app) = fixture("routes-html-screen");
    let (status, body, html) = get(&app, &format!("/html?{LETTER}"));
    assert_eq!(status, 200);
    assert!(body.contains("<section class=\"page\""));
    let header = |name: &str| {
        html.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(header("Content-Security-Policy").as_deref(), Some("sandbox"));
    assert_eq!(header("Content-Disposition"), None);
}

#[test]
fn the_html_download_keeps_full_resolution_pictures() {
    let (_root, app) = fixture("routes-html-download");
    let (status, body, html) = get(&app, &format!("/html?{LETTER}&download=1"));
    assert_eq!(status, 200);
    let header = |name: &str| {
        html.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(
        header("Content-Disposition").as_deref(),
        Some("attachment; filename*=UTF-8''Hello%20%3Cyou%3E.html")
    );
    assert_eq!(header("Content-Security-Policy").as_deref(), Some("sandbox"));
    let bytes = super::tests::letter(b"Hello <world> & friends");
    let doc = clarisworks::parse(&bytes).unwrap();
    let encoding = clarisworks::EncodingChoice::Auto.resolve(&doc);
    assert_eq!(body, clarisworks_render::render_html(&doc, encoding).unwrap());
}

#[test]
fn the_document_tab_offers_the_full_html_download() {
    let (_root, app) = fixture("routes-html-tab");
    let (_, page, _) = get(&app, &format!("/file?{LETTER}&tab=document"));
    assert!(page.contains("download=1"), "a download link");
    assert!(page.contains("download HTML"));
}

#[test]
fn every_tab_has_the_download_menu_with_excel_only_for_tables() {
    let (_root, app) = fixture("routes-download-menu");
    for tab in crate::serve::file_page::TABS {
        let (_, page, _) = get(&app, &format!("/file?{LETTER}&tab={tab}"));
        assert!(
            page.contains("<details id=\"downloads\" class=\"downloads\">"),
            "{tab}"
        );
        assert!(page.contains("format=docx"), "{tab}");
        assert!(
            page.contains("<span data-download=\"xlsx\" aria-disabled=\"true\""),
            "{tab}"
        );
    }
    let (_, sheet, _) = get(&app, "/file?p=Sheets%2FBudget&tab=info");
    assert!(sheet.contains("format=xlsx") && !sheet.contains("aria-disabled=\"true\" tabindex"));
    assert_eq!(
        crate::serve::assets::static_asset("/assets/lib/download-menu.js").status,
        200
    );
}
