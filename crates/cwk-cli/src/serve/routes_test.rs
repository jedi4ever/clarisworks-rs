use super::*;
use crate::serve::convert::convert;
use crate::serve::http::Method;
use crate::serve::test_root::support::pict::preview;
use crate::serve::test_root::support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};
use crate::serve::test_root::support::{document, text_frame, TextFrameSpec};
use crate::serve::test_root::TestRoot;
use std::sync::Arc;
use std::time::Duration;

pub(super) fn letter(text: &[u8]) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    let mut bytes = document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))]);
    bytes.extend(preview(&red_pict()));
    bytes
}

/// A real 4x4 PICT (from the decoder crate's encoder), without the 512-byte file header.
pub(super) fn red_pict() -> Vec<u8> {
    let rgba = [255u8, 0, 0, 255].repeat(16);
    let file = oxideav_pict::encode_rgba8(4, 4, &rgba, &oxideav_pict::EncodeOptions::default()).unwrap();
    file[512..].to_vec()
}

fn sheet() -> Vec<u8> {
    spreadsheet_document(5, &[stored(0, 0, sheet_cell_v5(3, &pascal(b"<Total>")))])
}

pub(super) fn app(root: &TestRoot) -> App {
    App {
        catalogue: Catalogue::new(root.path().to_path_buf()),
        conversions: Conversions::new(Arc::new(convert), 1 << 24, Duration::from_secs(30), 4),
        layouts: crate::serve::layouts::Layouts::new(2),
        encoding: "auto",
    }
}

pub(in crate::serve) fn fixture(name: &str) -> (TestRoot, App) {
    let root = TestRoot::new(name);
    root.file("Letters/Hello <you>.cwk", &letter(b"Hello <world> & friends"));
    root.file("Sheets/Budget", &sheet());
    root.file("broken.cwk", b"not a document at all");
    root.outside_file("secret.cwk", &letter(b"secret"));
    let app = app(&root);
    (root, app)
}

pub(in crate::serve) fn get(app: &App, target: &str) -> (u16, String, Response) {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let request = Request {
        method: Method::Get,
        path: path.into(),
        query: query.into(),
    };
    let response = app.handle(&request);
    (
        response.status,
        String::from_utf8_lossy(&response.body).into_owned(),
        response,
    )
}

pub(in crate::serve) const LETTER: &str = "p=Letters%2FHello%20%3Cyou%3E.cwk";

#[test]
fn index_lists_documents_with_and_without_extension() {
    let (_root, app) = fixture("routes-index");
    let (status, body, _) = get(&app, "/");
    assert_eq!(status, 200);
    assert!(body.contains("Hello &lt;you&gt;.cwk</a>"), "{body}");
    assert!(body.contains(">Budget</a>"));
    assert!(body.contains("3 documents"));
    let (_, found, _) = get(&app, "/?q=budget");
    assert!(found.contains("1 of 3 documents") && !found.contains("Hello"));
}

#[test]
fn file_page_defaults_to_the_sandboxed_document_tab() {
    let (_root, app) = fixture("routes-file");
    let (status, body, _) = get(&app, &format!("/file?{LETTER}"));
    assert_eq!(status, 200);
    assert!(body.contains(
        "<a class=\"current\" data-tab=\"1\" data-tab-name=\"document\" href=\"/file?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;tab=document\">document</a>"
    ));
    assert!(body.contains("<iframe class=\"document\" sandbox src=\"/html?p="));
    assert!(body.contains("<span aria-current=\"page\">Hello &lt;you&gt;.cwk</span>"));
    assert!(body.contains("next \u{2192}</a>"), "the next document is linked");
    let (status, html, response) = get(&app, &format!("/html?{LETTER}"));
    assert_eq!(status, 200);
    assert!(html.contains("Hello &lt;world&gt; &amp; friends"), "{html}");
    assert!(html.contains("<section class=\"page\""), "rendered pages: {html}");
    assert!(response
        .headers
        .contains(&("Content-Security-Policy".into(), "sandbox".into())));
}

#[test]
fn every_tab_renders() {
    let (_root, app) = fixture("routes-tabs");
    let tab = |name: &str| get(&app, &format!("/file?{LETTER}&tab={name}")).1;
    assert!(tab("info").contains("generation: AppleWorks6"));
    let text = tab("text");
    assert!(text.contains("<select name=\"enc\">") && text.contains("Hello &lt;world&gt;"));
    assert!(tab("pictures").contains("Hello &lt;you&gt;-preview."));
    assert!(tab("pdf").contains("<object class=\"pdf\" type=\"application/pdf\""));
    assert!(tab("json").contains("&quot;generation&quot;: &quot;AppleWorks6&quot;"));
    assert!(tab("tables").contains("No tables."));
    let sheet = get(&app, "/file?p=Sheets%2FBudget&tab=tables").1;
    assert!(
        sheet.contains("<table class=\"csv\"><tr><td>&lt;Total&gt;</td>"),
        "{sheet}"
    );
}

#[test]
fn downloads_have_their_types() {
    let (_root, app) = fixture("routes-downloads");
    let (status, _, pdf) = get(&app, &format!("/pdf?{LETTER}&download=1"));
    assert_eq!((status, pdf.content_type.as_str()), (200, "application/pdf"));
    assert!(pdf.body.starts_with(b"%PDF"));
    let disposition = &pdf.headers[0].1;
    assert_eq!(disposition, "attachment; filename*=UTF-8''Hello%20%3Cyou%3E.pdf");
    let (status, _, json) = get(&app, &format!("/json?{LETTER}"));
    assert_eq!(
        (status, json.content_type.as_str()),
        (200, "application/json; charset=utf-8")
    );
    let (status, csv, _) = get(
        &app,
        "/asset?p=Sheets%2FBudget&step=tables&name=Budget-sheet1.csv",
    );
    assert_eq!((status, csv.trim()), (200, "<Total>"));
    let (status, _, picture) = get(
        &app,
        &format!("/asset?{LETTER}&step=pictures&name=Hello%20%3Cyou%3E-preview.png"),
    );
    assert_eq!((status, picture.content_type.as_str()), (200, "image/png"));
}

#[test]
fn nothing_outside_the_root_or_unknown_is_served() {
    let (_root, app) = fixture("routes-refuse");
    for target in [
        "/file?p=..%2Fsecret.cwk",
        "/file?p=%2e%2e/secret.cwk",
        "/file?p=..%2Foutside%2Fsecret.cwk",
        "/pdf?p=%2Fetc%2Fpasswd",
        "/file",
        "/asset?p=Sheets%2FBudget&step=tables&name=..%2Fsecret.cwk",
        "/asset?p=Sheets%2FBudget&step=bogus&name=x",
        "/nothing",
        "/../secret.cwk",
    ] {
        assert_eq!(get(&app, target).0, 404, "{target}");
    }
}

#[test]
fn unparseable_documents_show_the_problem() {
    let (_root, app) = fixture("routes-broken");
    let (status, body, _) = get(&app, "/file?p=broken.cwk&tab=info");
    assert_eq!(status, 200);
    assert!(
        body.contains("<pre class=\"error\">info: failed\ncannot parse"),
        "{body}"
    );
    assert!(get(&app, "/html?p=broken.cwk").1.contains("document: failed"));
    assert_eq!(get(&app, "/pdf?p=broken.cwk").0, 500);
}
