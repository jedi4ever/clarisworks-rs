//! Embedding (ADR 0050): `embed=1`, and the `<clarisworks-viewer>` element on a host page of
//! another origin, opened over postMessage.

use e2e::http::encode;
use e2e::Harness;
use serde_json::json;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(e2e::paths::fixture(name)).expect("fixture")
}

#[tokio::test]
async fn embed_mode_hides_the_sidebar_and_links_the_full_viewer_and_the_download() {
    let Some(h) = Harness::start("embed", |site| site.file("sample.cwk", fixture("sample.cwk"))).await else {
        return;
    };
    let src = h.site.url("/files/sample.cwk");
    h.open_viewer(&format!("?embed=1&src={}", encode(&src))).await;
    h.browser
        .wait_js(
            r#"return document.getElementById("title").textContent === "sample.cwk""#,
            "the embedded file",
        )
        .await;
    let facts = h
        .browser
        .js(r#"const full = document.getElementById("embed-full"), dl = document.getElementById("embed-download");
            return {
                embed: document.body.classList.contains("embed"),
                sidebar: getComputedStyle(document.querySelector("nav.sidebar")).display,
                full: !full.hidden && full.offsetParent !== null, fullHref: full.href,
                download: !dl.hidden && dl.offsetParent !== null, downloadHref: dl.href, downloadName: dl.getAttribute("download"),
                share: document.getElementById("share").hidden,
            }"#)
        .await;
    assert_eq!(
        (facts["embed"].clone(), facts["sidebar"].clone()),
        (json!(true), json!("none")),
        "{facts}"
    );
    assert_eq!(
        (facts["full"].clone(), facts["download"].clone()),
        (json!(true), json!(true)),
        "{facts}"
    );
    let full = facts["fullHref"].as_str().unwrap();
    assert!(
        full.starts_with(&h.site.viewer_url()) && full.contains("src=") && !full.contains("embed=1"),
        "{full}"
    );
    assert_eq!(facts["downloadHref"], json!(src));
    assert_eq!(facts["downloadName"], "sample.cwk");
    assert_eq!(facts["share"], true, "no share button in embed mode");
    h.finish().await;
}

/// A host page on `https://localhost:<port>` with two viewers from `https://127.0.0.1:<port>`:
/// `#by-src` names a file, `#by-message` gets its bytes with `open()`. Events are recorded.
fn host_page(site: e2e::Site) -> String {
    let embed = site.url("/clarisworks-rs/embed.js");
    let src = site.url("/files/sample.cwk");
    format!(
        r#"<!DOCTYPE html><meta charset="utf-8"><title>host</title>
<clarisworks-viewer id="by-src" src="{src}" height="300"></clarisworks-viewer>
<clarisworks-viewer id="by-message" height="300"></clarisworks-viewer>
<script type="module">
import "{embed}";
window.events = [];
for (const viewer of document.querySelectorAll("clarisworks-viewer")) {{
  for (const type of ["clarisworks-ready", "clarisworks-opened", "clarisworks-failed"]) {{
    viewer.addEventListener(type, (event) => window.events.push({{ id: viewer.id, ...event.detail }}));
  }}
}}
</script>"#
    )
}

#[tokio::test]
async fn the_custom_element_opens_files_by_src_and_by_postmessage_and_reports_kind_and_pages() {
    let Some(h) = Harness::start("element", |site| {
        site.file("sample.cwk", fixture("sample.cwk"))
            .file("hello.cwk", fixture("hello.cwk"))
    })
    .await
    else {
        return;
    };
    // The page is built after the site started, since it names the site's port.
    let page = host_page(h.site);
    let host = e2e::Site::builder(e2e::paths::dist())
        .page("host.html", &page)
        .start();
    h.browser.goto(&host.other_origin_url("/pages/host.html")).await;
    h.browser
        .wait_js(
            r#"return window.events && window.events.some((e) => e.id === "by-src" && e.type === "clarisworks:opened")"#,
            "the src viewer's opened event",
        )
        .await;
    let posted = h.site.url("/files/hello.cwk");
    let script = format!(
        r#"const done = arguments[0];
        const viewer = document.getElementById("by-message");
        viewer.addEventListener("clarisworks-opened", (event) => done(event.detail), {{ once: true }});
        fetch({posted:?}).then((r) => r.arrayBuffer()).then((bytes) => viewer.open("hello.cwk", bytes));"#
    );
    let opened = h.browser.js_async(&script).await;
    assert_eq!(
        opened,
        json!({"type": "clarisworks:opened", "kind": "WordProcessing", "pages": 1})
    );
    let events = h.browser.js("return window.events").await;
    let by_src = events
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "by-src" && e["type"] == "clarisworks:opened");
    assert_eq!(by_src.unwrap()["kind"], "WordProcessing", "{events}");
    // Nothing but kind and pages goes out: no text, name or bytes.
    assert!(
        !events.to_string().contains("sample") && !events.to_string().contains("Hello"),
        "{events}"
    );
    h.finish().await;
}
