//! The download menu's keys in the static viewer: d opens it on what the tab shows, arrows
//! move, Enter saves, Esc and d close it; the keyboard help lists it.

#[path = "common/menu.rs"]
mod menu;
#[path = "common/pages.rs"]
mod pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;
use pages::press;
use serde_json::json;
use thirtyfour::Key;

/// Sends `key` to the page itself (the focus off any entry first, so no click closes the menu).
async fn page_key(h: &Harness, key: &str) {
    h.browser.js("document.activeElement.blur(); return 0").await;
    let body = h
        .browser
        .client()
        .find(thirtyfour::By::Css("body"))
        .await
        .expect("body");
    body.send_keys(key).await.expect("send the key");
}

#[tokio::test]
async fn d_opens_the_menu_on_the_tabs_format_and_the_keys_drive_it() {
    let Some(h) = Harness::start("download-keys", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    h.browser.click("#try-sample").await;
    synthetic::wait_opened(&h.browser, "sample.cwk").await;
    page_key(&h, "d").await;
    let now = menu::state(&h.browser).await;
    assert_eq!(
        (now["open"].clone(), now["focus"].clone()),
        (json!(true), json!("html")),
        "{now}"
    );
    press(&h, &Key::Down.value().to_string()).await;
    assert_eq!(menu::state(&h.browser).await["focus"], json!("markdown"));
    press(&h, &Key::Up.value().to_string()).await;
    press(&h, &Key::Up.value().to_string()).await;
    assert_eq!(
        menu::state(&h.browser).await["focus"],
        json!("xlsx"),
        "Excel is reachable, greyed or not"
    );
    press(&h, &Key::Escape.value().to_string()).await;
    let now = menu::state(&h.browser).await;
    assert_eq!(
        (now["open"].clone(), now["summary"].clone()),
        (json!(false), json!(true)),
        "{now}"
    );
    page_key(&h, "d").await;
    assert_eq!(menu::state(&h.browser).await["open"], json!(true));
    page_key(&h, "d").await;
    assert_eq!(
        menu::state(&h.browser).await["open"],
        json!(false),
        "d again closes it"
    );

    page_key(&h, "6").await;
    h.browser
        .wait_js(
            r##"return document.querySelector("#tabs button.current").dataset.tab === "pdf""##,
            "the pdf tab",
        )
        .await;
    page_key(&h, "d").await;
    assert_eq!(menu::state(&h.browser).await["focus"], json!("pdf"));
    press(&h, &Key::Enter.value().to_string()).await;
    let pdf = menu::saved(&h.browser, "sample.pdf").await;
    menu::check("pdf", &pdf, "");
    assert_eq!(
        menu::state(&h.browser).await["open"],
        json!(false),
        "Enter saved and closed it"
    );

    page_key(&h, "?").await;
    let help = h.browser.wait_js(r#"return document.getElementById("help").classList.contains("open") && document.getElementById("help").innerText"#, "the help").await;
    assert!(
        help.as_str().unwrap().contains("download menu: PDF, Word, Excel"),
        "{help}"
    );
    h.finish().await;
}
