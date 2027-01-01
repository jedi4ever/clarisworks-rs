//! The static viewer's download menu (docs/web-viewer.md): one "download ▾" control in the
//! top bar on every tab, every export saved from the document tab, Excel greyed out without
//! tables, the d key, and the menu in embed mode.

#[path = "common/menu.rs"]
mod menu;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::http::encode;
use e2e::Harness;
use serde_json::json;

/// Remembers the type of every Blob the page turns into a URL (the saved files' MIME types).
const RECORD_TYPES: &str = r"window.blobTypes = []; const make = URL.createObjectURL;
    URL.createObjectURL = (b) => { window.blobTypes.push(b.type); return make.call(URL, b); }; return 0";

const MIME: [(&str, &str); 7] = [
    ("pdf", "application/pdf"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    ("html", "text/html;charset=utf-8"),
    ("markdown", "text/markdown;charset=utf-8"),
    ("text", "text/plain;charset=utf-8"),
    ("json", "application/json"),
];

async fn open_sample(h: &Harness) {
    h.open_viewer("").await;
    h.browser.click("#try-sample").await;
    synthetic::wait_opened(&h.browser, "sample.cwk").await;
}

#[tokio::test]
async fn every_export_saves_from_the_document_tab_and_the_menu_is_on_every_tab() {
    let Some(h) = Harness::start("download-menu", |site| site).await else {
        return;
    };
    open_sample(&h).await;
    let entries = menu::entries(&h.browser).await;
    let labels: Vec<&str> = (entries.as_array().unwrap().iter())
        .map(|e| e["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, menu::LABELS);
    let tables = !h
        .browser
        .js(r#"return document.querySelector('#tabs button[data-tab="tables"]').disabled"#)
        .await
        .as_bool()
        .unwrap();
    assert_eq!(
        entries[2]["disabled"],
        json!(!tables),
        "Excel follows the tables: {entries}"
    );
    h.browser.js(RECORD_TYPES).await;
    for ((id, ext), (_, mime)) in menu::FORMATS.into_iter().zip(MIME) {
        if id == "xlsx" && !tables {
            continue;
        }
        let bytes = menu::save(&h.browser, id, &format!("sample.{ext}")).await;
        menu::check(ext, &bytes, "A sample ClarisWorks document");
        let last = h
            .browser
            .js("return window.blobTypes[window.blobTypes.length - 1]")
            .await;
        assert_eq!(last, json!(mime), "{id}");
        assert_eq!(
            menu::state(&h.browser).await["open"],
            json!(false),
            "{id} closes the menu"
        );
    }
    let current = r##"return document.querySelector("#tabs button.current").dataset.tab"##;
    assert_eq!(
        h.browser.js(current).await,
        json!("document"),
        "still on the document tab"
    );
    for tab in ["info", "text", "pdf", "json", "markdown", "document"] {
        h.browser
            .click(&format!(r#"#tabs button[data-tab="{tab}"]"#))
            .await;
        h.browser
            .wait_js(
                &format!(
                    r##"return document.querySelector("#tabs button.current").dataset.tab === "{tab}""##
                ),
                tab,
            )
            .await;
        assert!(menu::visible(&h.browser).await, "the menu on the {tab} tab");
    }
    h.browser.click("#downloads > summary").await;
    menu::shot(&h.browser, "download-menu-viewer").await;
    h.finish().await;
}

#[tokio::test]
async fn excel_is_greyed_out_without_tables_and_saves_a_spreadsheet() {
    let Some(h) = Harness::start("download-menu-excel", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    let dir = e2e::paths::scratch_dir("download-menu-excel-files");
    let hello = std::fs::read(e2e::paths::fixture("hello.cwk")).expect("hello fixture");
    let paths = synthetic::write_files(
        &dir,
        vec![("hello.cwk", hello), ("sheet.cwk", synthetic::spreadsheet())],
    );
    synthetic::upload(&h.browser, &paths).await;
    synthetic::wait_opened(&h.browser, "hello.cwk").await;
    let excel = &menu::entries(&h.browser).await[2];
    assert_eq!(excel["disabled"], json!(true), "{excel}");
    assert!(
        excel["why"].as_str().unwrap().contains("spreadsheet or database"),
        "{excel}"
    );
    h.browser.click("#downloads > summary").await;
    h.browser.click(r#"#downloads [data-download="xlsx"]"#).await;
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    assert!(
        !h.browser.downloads.join("hello.xlsx").exists(),
        "a greyed-out entry saves nothing"
    );
    menu::shot(&h.browser, "download-menu-viewer-no-tables").await;
    let docx = menu::save(&h.browser, "docx", "hello.docx").await;
    menu::check("docx", &docx, "");
    h.browser.click("#title").await;
    h.browser.js("document.activeElement.blur(); return 0").await;
    let body = h
        .browser
        .client()
        .find(thirtyfour::By::Css("body"))
        .await
        .expect("body");
    body.send_keys("j").await.expect("j");
    synthetic::wait_opened(&h.browser, "sheet.cwk").await;
    assert_eq!(menu::entries(&h.browser).await[2]["disabled"], json!(false));
    let xlsx = menu::save(&h.browser, "xlsx", "sheet.xlsx").await;
    menu::check("xlsx", &xlsx, "");
    std::fs::remove_dir_all(&dir).expect("remove the scratch files");
    h.finish().await;
}

#[tokio::test]
async fn embed_mode_keeps_the_download_menu() {
    let sample = std::fs::read(e2e::paths::fixture("sample.cwk")).expect("sample fixture");
    let Some(h) = Harness::start("download-menu-embed", |site| site.file("sample.cwk", sample)).await else {
        return;
    };
    let src = h.site.url("/files/sample.cwk");
    h.open_viewer(&format!("?embed=1&src={}", encode(&src))).await;
    synthetic::wait_opened(&h.browser, "sample.cwk").await;
    assert!(menu::visible(&h.browser).await, "the menu in embed mode");
    let pdf = menu::save(&h.browser, "pdf", "sample.pdf").await;
    menu::check("pdf", &pdf, "");
    h.browser.click("#downloads > summary").await;
    menu::shot(&h.browser, "download-menu-embed").await;
    (h.browser.client().set_window_rect(0, 0, 390, 800).await).expect("a phone-width window");
    menu::shot(&h.browser, "download-menu-embed-narrow").await;
    h.finish().await;
}
