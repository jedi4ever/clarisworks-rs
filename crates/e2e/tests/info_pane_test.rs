//! The info pane (ADR 0060): facts, media thumbnails and page thumbnails; the keys i and Esc;
//! embed mode (closed at first, the page from the URL, the element's `page` and `goto`).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::http::encode;
use e2e::Harness;
use thirtyfour::Key;

const PANE_OPEN: &str = r#"const p = document.getElementById("info-pane"); return !p.hidden && getComputedStyle(p).display !== "none""#;
const PANE_CLOSED: &str = r#"return document.getElementById("info-pane").hidden"#;

async fn key(h: &Harness, key: &str) {
    let body = h
        .browser
        .client()
        .find(thirtyfour::By::Css("body"))
        .await
        .expect("body");
    body.send_keys(key).await.expect("send the key");
}

#[tokio::test]
async fn the_info_pane_shows_kind_pages_and_a_thumbnail_of_the_picture() {
    let Some(h) = Harness::start("info-pane", |site| {
        site.file("paint.cwk", synthetic::painting_document())
    })
    .await
    else {
        return;
    };
    h.open_viewer(&format!("?src={}", encode(&h.site.url("/files/paint.cwk"))))
        .await;
    synthetic::wait_opened(&h.browser, "paint.cwk").await;
    h.browser.wait_js(PANE_CLOSED, "the pane closed at first").await;
    key(&h, "i").await;
    h.browser.wait_js(PANE_OPEN, "i opens the pane").await;
    let facts = h
        .browser
        .wait_js(r##"const rows = [...document.querySelectorAll("#info-pane table.facts tr")];
            return rows.length > 0 && Object.fromEntries(rows.map((r) => [r.cells[0].textContent, r.cells[1].textContent]))"##, "the facts")
        .await;
    assert_eq!(facts["kind"], "painting", "{facts}");
    assert_eq!(facts["pages"], "1", "{facts}");
    assert_eq!(facts["saved by"], "AppleWorks 6", "{facts}");
    assert_eq!(facts["pictures"], "1", "{facts}");
    // Regression: a left-out note once showed as the text "null" above the page thumbnails.
    let text = h
        .browser
        .js(r#"return document.getElementById("info-pane").innerText"#)
        .await;
    assert!(!text.as_str().unwrap().contains("null"), "{text}");
    // The bitmap's PNG, from the pictures tab's files, as a thumbnail that opens full size.
    let media = h
        .browser
        .wait_js(r##"const img = document.querySelector("#info-pane figure.media img"); return img && img.complete && img.naturalWidth > 0
            && { width: img.naturalWidth, link: img.closest("a").getAttribute("target"), download: document.querySelector("#info-pane figure.media a[download]").getAttribute("download") }"##, "the media thumbnail")
        .await;
    assert_eq!(media["width"], 4, "{media}");
    assert_eq!(media["link"], "_blank", "{media}");
    let saved = std::path::Path::new(media["download"].as_str().unwrap());
    assert!(saved.extension().is_some_and(|e| e == "png"), "{media}");
    h.browser
        .wait_js(r#"const img = document.querySelector('#info-pane .pane-pages button[data-page="1"] img'); return img && img.src.startsWith("blob:") && img.naturalWidth > 0"#, "the page thumbnail")
        .await;
    // A page thumbnail jumps to the page in the document view, from another tab too.
    h.browser.click(r#"#tabs button[data-tab="text"]"#).await;
    h.browser
        .click(r#"#info-pane .pane-pages button[data-page="1"]"#)
        .await;
    h.browser.wait_js(r#"return document.querySelector('#tabs button[data-tab="document"]').classList.contains("current") && document.querySelector("iframe.document") !== null"#, "the document view").await;
    key(&h, &Key::Escape.value().to_string()).await;
    h.browser.wait_js(PANE_CLOSED, "Esc closes the pane").await;
    h.finish().await;
}

/// A host page on another origin with one `<clarisworks-viewer>` at page 2 of `long.cwk`.
fn host_page(site: e2e::Site) -> String {
    let embed = site.url("/clarisworks-rs/embed.js");
    let src = site.url("/files/long.cwk");
    format!(
        r#"<!DOCTYPE html><meta charset="utf-8"><title>host</title>
<clarisworks-viewer id="viewer" src="{src}" page="2" height="500"></clarisworks-viewer>
<script type="module">
import "{embed}";
window.events = [];
document.getElementById("viewer").addEventListener("clarisworks-opened", (event) => window.events.push(event.detail));
</script>"#
    )
}

/// The embedded viewer's page: its URL's page and where its document frame points.
async fn framed_page(h: &Harness) -> serde_json::Value {
    let client = h.browser.client();
    // The element's iframe, in its shadow root.
    let iframe = (client
        .execute(
            r#"return document.querySelector("clarisworks-viewer").shadowRoot.querySelector("iframe")"#,
            Vec::new(),
        )
        .await)
        .and_then(thirtyfour::prelude::ScriptRet::element)
        .expect("the element's iframe");
    iframe.enter_frame().await.expect("enter the viewer frame");
    let value = h
        .browser
        .js(r##"const f = document.querySelector("iframe.document");
            return { url: new URL(location.href).searchParams.get("page"), frame: f && f.getAttribute("src").replace(/^.*#/, "#"),
                embed: document.body.classList.contains("embed"), pane: document.getElementById("info-pane").hidden }"##)
        .await;
    client.enter_parent_frame().await.expect("back to the host");
    value
}

#[tokio::test]
async fn embedded_the_page_attribute_and_goto_message_move_the_page_and_the_pane_stays_closed() {
    let Some(h) = Harness::start("embed-pages", |site| {
        site.file("long.cwk", synthetic::long_letter())
    })
    .await
    else {
        return;
    };
    let host = e2e::Site::builder(e2e::paths::dist())
        .page("host.html", &host_page(h.site))
        .start();
    h.browser.goto(&host.other_origin_url("/pages/host.html")).await;
    h.browser
        .wait_js(
            "return window.events && window.events.length === 1",
            "the opened event",
        )
        .await;
    let mut now = serde_json::Value::Null;
    for _ in 0..50 {
        now = framed_page(&h).await;
        if now["frame"] == "#page-2" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(
        now,
        serde_json::json!({"url": "2", "frame": "#page-2", "embed": true, "pane": true})
    );
    // A new `page` attribute goes over postMessage (clarisworks:goto): no reload.
    h.browser
        .js(r#"document.getElementById("viewer").setAttribute("page", "3"); return null"#)
        .await;
    for _ in 0..50 {
        now = framed_page(&h).await;
        if now["frame"] == "#page-3" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(now["frame"], "#page-3", "{now}");
    assert_eq!(now["url"], "3", "{now}");
    assert_eq!(
        h.browser.js("return window.events.length").await,
        1,
        "the frame did not reload"
    );
    h.finish().await;
}
