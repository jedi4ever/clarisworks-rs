//! Opening files: the file input, `?src=` from a CORS host, and what `src` refuses.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::http::encode;
use e2e::Harness;

fn hello() -> Vec<u8> {
    std::fs::read(e2e::paths::fixture("hello.cwk")).expect("hello fixture")
}

const TEXT_SHOWS_HELLO: &str = r##"const t = document.querySelector("#content pre.text");
    return t && t.textContent.includes("Hello from ClarisWorks.")"##;

const ERROR_TEXT: &str =
    r##"const e = document.querySelector("#content .error"); return e && e.textContent"##;

#[tokio::test]
async fn a_file_picked_with_the_file_input_opens() {
    let Some(h) = Harness::start("upload", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &[e2e::paths::fixture("hello.cwk")]).await;
    synthetic::wait_opened(&h.browser, "hello.cwk").await;
    h.browser.click(r#"#tabs button[data-tab="text"]"#).await;
    h.browser.wait_js(TEXT_SHOWS_HELLO, "the text of hello.cwk").await;
    assert_eq!(
        h.browser
            .js(r#"return document.getElementById("count").textContent"#)
            .await,
        "1 documents"
    );
    h.finish().await;
}

#[tokio::test]
async fn src_names_a_file_on_a_cors_host_and_it_opens_in_the_asked_view() {
    let Some(h) = Harness::start("src", |site| site.file("hello.cwk", hello())).await else {
        return;
    };
    let src = h.site.url("/files/hello.cwk");
    h.open_viewer(&format!("?src={}&view=text", encode(&src))).await;
    h.browser
        .wait_js(TEXT_SHOWS_HELLO, "the remote file in the text view")
        .await;
    assert_eq!(
        h.browser
            .js(r#"return document.getElementById("title").textContent"#)
            .await,
        "hello.cwk"
    );
    // A file from src gets the share / embed button.
    h.browser
        .wait_js(
            r#"return !document.getElementById("share").hidden"#,
            "the share button",
        )
        .await;
    h.finish().await;
}

#[tokio::test]
async fn src_with_an_http_url_is_refused_with_a_note() {
    let Some(h) = Harness::start("src-http", |site| site).await else {
        return;
    };
    h.open_viewer(&format!("?src={}", encode("http://127.0.0.1:9/a.cwk")))
        .await;
    let note = h.browser.wait_js(ERROR_TEXT, "the refusal note").await;
    assert!(
        note.as_str()
            .unwrap()
            .contains("src must be an https:// URL (not http:)"),
        "{note}"
    );
    assert_eq!(
        h.browser
            .js(r#"return document.getElementById("count").textContent"#)
            .await,
        "no files yet"
    );
    h.finish().await;
}

#[tokio::test]
async fn src_on_a_host_without_cors_says_what_the_host_must_send() {
    let Some(h) = Harness::start("src-nocors", |site| site.file("hello.cwk", hello())).await else {
        return;
    };
    // Another origin (localhost), no Access-Control-Allow-Origin: the browser blocks the read.
    let src = h.site.other_origin_url("/nocors/hello.cwk");
    h.open_viewer(&format!("?src={}", encode(&src))).await;
    let note = h.browser.wait_js(ERROR_TEXT, "the CORS note").await;
    assert!(
        note.as_str().unwrap().contains("Access-Control-Allow-Origin"),
        "{note}"
    );
    // The only console errors are the browser's own report of the blocked read.
    let errors = h.browser.console_errors().await;
    assert!(
        errors
            .iter()
            .all(|e| e.contains("CORS") || e.contains("Failed to fetch") || e.contains("ERR_FAILED")),
        "{errors:#?}"
    );
    h.browser.close().await;
}
