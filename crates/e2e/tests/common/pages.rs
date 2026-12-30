//! Helpers of the page grid tests (ADR 0060): keys to the focused element, the pager's count,
//! where the page is, and `long.cwk` opened by `?src=`.
// Shared by several test files; each uses only some of the helpers.
#![allow(dead_code)]

use crate::synthetic;
use e2e::http::encode;
use e2e::Harness;

/// Sends `key` to whatever has the focus (the grid moves the focus between its cells).
pub async fn press(h: &Harness, key: &str) {
    let active = h
        .browser
        .client()
        .active_element()
        .await
        .expect("the focused element");
    active.send_keys(key).await.expect("send the key");
}

/// The page count the document view's pager shows (" of N"), once it is known.
pub async fn pager_count(h: &Harness) -> u64 {
    let text = h
        .browser
        .wait_js(
            r#"const of = document.querySelector(".pager .of"); return of && of.textContent.trim()"#,
            "the pager's page count",
        )
        .await;
    text.as_str()
        .unwrap()
        .trim_start_matches("of ")
        .parse()
        .expect("a page count")
}

/// The URL's page, the pager's page and where the document frame points.
pub async fn where_now(h: &Harness) -> serde_json::Value {
    h.browser
        .js(r##"const f = document.querySelector("iframe.document");
            return { url: new URL(location.href).searchParams.get("page"), input: document.getElementById("page-input").value,
                frame: f && f.getAttribute("src").replace(/^.*#/, "#") }"##)
        .await
}

pub async fn open_long(h: &Harness, query: &str) {
    let src = h.site.url("/files/long.cwk");
    h.open_viewer(&format!("?src={}{query}", encode(&src))).await;
    synthetic::wait_opened(&h.browser, "long.cwk").await;
}
