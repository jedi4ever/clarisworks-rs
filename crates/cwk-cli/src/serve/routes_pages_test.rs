//! The page grid's and info pane's data routes (ADR 0065): content types, bad page
//! numbers, paths outside the root, the layout cache, and the same output as the web
//! viewer's exports (`summaryJson`, `documentInfo`, `pageSvg`).

use super::tests::{app, fixture, get, LETTER};
use crate::serve::test_root::support::{document, text_frame, TextFrameSpec};
use crate::serve::test_root::TestRoot;
use clarisworks_wasm::viewer::OpenedDocument;
use serde_json::Value;

/// A word-processing document long enough for several pages.
fn long_letter(paragraphs: usize) -> Vec<u8> {
    let mut text =
        "Paragraph of a long synthetic letter with enough words to fill pages.\r".repeat(paragraphs);
    text.push('\0');
    document(6, &[text_frame(&TextFrameSpec::main(6, vec![text.as_bytes()]))])
}

fn json(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

#[test]
fn info_json_is_what_the_web_viewer_exports() {
    let root = TestRoot::new("routes-pages-info");
    let bytes = long_letter(160);
    root.file("long.cwk", &bytes);
    let app = app(&root);
    let (status, body, response) = get(&app, "/info.json?p=long.cwk");
    assert_eq!(
        (status, response.content_type.as_str()),
        (200, "application/json; charset=utf-8")
    );
    let served = json(&body);
    let wasm = OpenedDocument::open(&bytes, "long.cwk").unwrap();
    assert_eq!(served["summary"], json(&wasm.summary_json()));
    assert_eq!(served["info"], json(&wasm.document_info("auto").unwrap()));
    assert!(served["info"]["pages"].as_u64().unwrap() > 1, "{body}");
    assert_eq!(served["file"]["size"], bytes.len());
    assert!(served["file"]["lastModified"].as_u64().unwrap() > 0);
}

#[test]
fn page_svg_is_the_web_viewers_page_and_checks_the_number() {
    let root = TestRoot::new("routes-pages-svg");
    let bytes = long_letter(160);
    root.file("long.cwk", &bytes);
    let app = app(&root);
    let wasm = OpenedDocument::open(&bytes, "long.cwk").unwrap();
    let count = wasm.page_count("auto").unwrap();
    for page in [1, count] {
        let (status, body, response) = get(&app, &format!("/page.svg?p=long.cwk&n={page}"));
        assert_eq!(
            (status, response.content_type.as_str()),
            (200, "image/svg+xml; charset=utf-8")
        );
        assert_eq!(body, wasm.page_svg("auto", page).unwrap(), "page {page}");
    }
    for bad in [
        "",
        "&n=",
        "&n=0",
        "&n=-1",
        "&n=two",
        "&n=1.5",
        "&n=99999999999999999999999",
    ] {
        let (status, body, _) = get(&app, &format!("/page.svg?p=long.cwk{bad}"));
        assert_eq!(status, 400, "{bad}: {body}");
    }
    let (status, body, _) = get(&app, &format!("/page.svg?p=long.cwk&n={}", count + 1));
    assert_eq!(status, 404);
    assert!(
        body.contains(&format!("the document has {count} page(s)")),
        "{body}"
    );
    assert_eq!(app.layouts.len(), 1, "one layout for every page and route");
}

#[test]
fn the_routes_refuse_paths_outside_the_root() {
    let (_root, app) = fixture("routes-pages-outside");
    for route in ["/page.svg", "/info.json", "/media.json"] {
        for p in [
            "",
            "p=..%2Foutside%2Fsecret.cwk",
            "p=Letters%2F..%2F..%2Foutside%2Fsecret.cwk",
            "p=%2Fetc%2Fpasswd",
            "p=Letters",
            "p=missing.cwk",
        ] {
            let (status, _, _) = get(&app, &format!("{route}?{p}&n=1"));
            assert_eq!(status, 404, "{route}?{p}");
        }
    }
    assert_eq!(app.layouts.len(), 0, "nothing was laid out");
}

#[test]
fn a_broken_file_fails_and_a_changed_file_is_laid_out_again() {
    let (root, app) = fixture("routes-pages-broken");
    let (status, body, _) = get(&app, "/info.json?p=broken.cwk");
    assert_eq!(status, 500);
    assert!(body.starts_with("info: failed\ncannot parse"), "{body}");
    assert_eq!(get(&app, "/page.svg?p=broken.cwk&n=1").0, 500);

    root.file("grows.cwk", &long_letter(1));
    let pages = |app: &super::App| json(&get(app, "/info.json?p=grows.cwk").1)["info"]["pages"].clone();
    assert_eq!(pages(&app), 1);
    root.file("grows.cwk", &long_letter(160));
    assert!(
        pages(&app).as_u64().unwrap() > 1,
        "the new version, not the cached one"
    );
}

#[test]
fn media_json_lists_the_pictures_with_their_asset_routes() {
    let (_root, app) = fixture("routes-pages-media");
    let (status, body, response) = get(&app, &format!("/media.json?{LETTER}"));
    assert_eq!(
        (status, response.content_type.as_str()),
        (200, "application/json; charset=utf-8")
    );
    let files = json(&body)["files"].as_array().unwrap().clone();
    assert!(!files.is_empty(), "{body}");
    let first = &files[0];
    assert_eq!(first["mime"], "image/png");
    let url = first["url"].as_str().unwrap();
    assert!(
        url.starts_with("/asset?p=Letters%2FHello%20%3Cyou%3E.cwk&step=pictures&name="),
        "{url}"
    );
    let (status, _, picture) = get(&app, url);
    assert_eq!((status, picture.content_type.as_str()), (200, "image/png"));
}

#[test]
fn the_file_page_carries_the_grid_the_pane_and_the_asked_page() {
    let (_root, app) = fixture("routes-pages-file");
    let (_, body, _) = get(&app, &format!("/file?{LETTER}&page=7"));
    assert!(
        body.contains("sandbox src=\"/html?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;enc=auto#page-7\""),
        "{body}"
    );
    for id in [
        "grid-button",
        "info-button",
        "pager-slot",
        "grid",
        "info-pane",
        "page-note",
        "content",
    ] {
        assert!(body.contains(&format!("id=\"{id}\"")), "{id}");
    }
    assert!(
        body.contains("data-path=\"Letters/Hello &lt;you&gt;.cwk\" data-enc=\"auto\" data-tab=\"document\"")
    );
    let (_, pdf, _) = get(&app, &format!("/file?{LETTER}&tab=pdf&page=3"));
    assert!(
        pdf.contains("data=\"/pdf?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;enc=auto#page=3\""),
        "{pdf}"
    );
    for page in ["1", "0", "-2", "x", "3%23x"] {
        let (_, body, _) = get(&app, &format!("/file?{LETTER}&page={page}"));
        assert!(
            body.contains("enc=auto\" title=\"document\""),
            "page={page}: no fragment"
        );
    }
}
