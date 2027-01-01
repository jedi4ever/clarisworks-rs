//! `cwk serve`'s download menu (docs/viewer.md): the same "download ▾" control and entries
//! as the web viewer on every tab, every export saved from the document tab with its MIME
//! type, Excel greyed out without tables, and the d key.

#[path = "common/menu.rs"]
mod menu;
#[path = "common/serve_pages.rs"]
mod serve_pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use serde_json::json;
use serve_pages::Served;
use thirtyfour::Key;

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
    ("html", "text/html; charset=utf-8"),
    ("markdown", "text/markdown; charset=utf-8"),
    ("text", "text/plain; charset=utf-8"),
    ("json", "application/json; charset=utf-8"),
];

/// The Content-Type of entry `id`'s link (asked with a HEAD-less GET from the page).
async fn mime(s: &Served, id: &str) -> serde_json::Value {
    let script = format!(
        r#"const done = arguments[0]; fetch(document.querySelector('#downloads [data-download="{id}"]').href)
            .then((r) => done(r.headers.get("content-type")), (e) => done(String(e)))"#
    );
    s.browser.js_async(&script).await
}

#[tokio::test]
async fn every_export_saves_from_the_document_tab_and_the_menu_is_on_every_tab() {
    let Some(s) = Served::start("serve-download-menu").await else {
        return;
    };
    s.open("p=long.cwk").await;
    assert!(menu::visible(&s.browser).await);
    let entries = menu::entries(&s.browser).await;
    let labels: Vec<&str> = (entries.as_array().unwrap().iter())
        .map(|e| e["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, menu::LABELS);
    assert_eq!(
        entries[2]["disabled"],
        json!(true),
        "a letter has no tables: {entries}"
    );
    assert!(entries[2]["why"]
        .as_str()
        .unwrap()
        .contains("spreadsheet or database"));
    for ((id, ext), (_, kind)) in menu::FORMATS.into_iter().zip(MIME) {
        if id == "xlsx" {
            continue;
        }
        assert_eq!(mime(&s, id).await, json!(kind), "{id}");
        let bytes = menu::save(&s.browser, id, &format!("long.{ext}")).await;
        menu::check(ext, &bytes, "Paragraph of a long synthetic letter");
    }
    s.browser.click("#downloads > summary").await;
    s.browser.click(r#"#downloads [data-download="xlsx"]"#).await;
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    assert!(
        !s.browser.downloads.join("long.xlsx").exists(),
        "a greyed-out entry saves nothing"
    );
    menu::shot(&s.browser, "download-menu-serve").await;
    for tab in ["info", "text", "pictures", "pdf", "json", "markdown"] {
        s.open(&format!("p=long.cwk&tab={tab}")).await;
        assert!(menu::visible(&s.browser).await, "the menu on the {tab} tab");
    }
    s.open("p=sheet.cwk&tab=tables").await;
    assert_eq!(menu::entries(&s.browser).await[2]["disabled"], json!(false));
    assert_eq!(mime(&s, "xlsx").await, json!(MIME[2].1));
    let xlsx = menu::save(&s.browser, "xlsx", "sheet.xlsx").await;
    menu::check("xlsx", &xlsx, "");
    s.finish().await;
}

#[tokio::test]
async fn d_opens_the_menu_on_the_tabs_format_and_esc_closes_it() {
    let Some(s) = Served::start("serve-download-keys").await else {
        return;
    };
    s.open("p=long.cwk").await;
    s.key("d").await;
    let now = menu::state(&s.browser).await;
    assert_eq!(
        (now["open"].clone(), now["focus"].clone()),
        (json!(true), json!("html")),
        "{now}"
    );
    s.press(&Key::Down.value().to_string()).await;
    assert_eq!(menu::state(&s.browser).await["focus"], json!("markdown"));
    s.press(&Key::Escape.value().to_string()).await;
    let now = menu::state(&s.browser).await;
    assert_eq!(
        (now["open"].clone(), now["summary"].clone()),
        (json!(false), json!(true)),
        "{now}"
    );
    assert!(
        s.browser
            .js("return location.search")
            .await
            .as_str()
            .unwrap()
            .contains("long.cwk"),
        "Esc stayed on the file page"
    );
    s.key("d").await;
    s.key("d").await;
    assert_eq!(
        menu::state(&s.browser).await["open"],
        json!(false),
        "d again closes it"
    );
    s.open("p=long.cwk&tab=pdf").await;
    s.key("d").await;
    assert_eq!(menu::state(&s.browser).await["focus"], json!("pdf"));
    s.press(&Key::Enter.value().to_string()).await;
    let pdf = menu::saved(&s.browser, "long.pdf").await;
    menu::check("pdf", &pdf, "");
    s.key("?").await;
    let help = s.wait(r#"return document.getElementById("help").classList.contains("open") && document.getElementById("help").innerText"#, "the help").await;
    assert!(
        help.as_str().unwrap().contains("download menu: PDF, Word, Excel"),
        "{help}"
    );
    s.finish().await;
}
