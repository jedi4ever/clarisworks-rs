//! The landing page and "try a sample" (ADR 0050), in headless Chrome.

use e2e::Harness;

#[tokio::test]
async fn the_landing_page_shows_the_drop_zone_privacy_line_and_github_ribbon() {
    let Some(h) = Harness::start("landing", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    let facts = h
        .browser
        .js(r##"return {
            drop: Boolean(document.querySelector(".dropzone #choose")) && Boolean(document.querySelector("#try-sample")),
            privacy: document.querySelector(".privacy").textContent,
            ribbon: document.querySelector("a.repo-ribbon").getAttribute("href"),
            ribbonText: document.querySelector("a.repo-ribbon").textContent,
            tabsDisabled: [...document.querySelectorAll("#tabs button")].every((b) => b.disabled),
            tabs: document.querySelectorAll("#tabs button").length,
        }"##)
        .await;
    assert_eq!(facts["drop"], true, "{facts}");
    assert!(
        facts["privacy"]
            .as_str()
            .unwrap()
            .contains("never leaves your browser"),
        "{facts}"
    );
    assert_eq!(facts["ribbon"], "https://github.com/jedi4ever/clarisworks-rs");
    assert_eq!(facts["ribbonText"], "View on GitHub");
    assert_eq!(
        (facts["tabs"].as_u64(), facts["tabsDisabled"].as_bool()),
        (Some(8), Some(true))
    );
    h.finish().await;
}

#[tokio::test]
async fn try_a_sample_opens_the_synthetic_sample_and_shows_its_text() {
    let Some(h) = Harness::start("sample", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    h.browser.click("#try-sample").await;
    h.browser
        .wait_js(
            r#"return document.querySelector("iframe.document") !== null"#,
            "the document frame",
        )
        .await;
    assert_eq!(
        h.browser
            .js(r#"return document.getElementById("title").textContent"#)
            .await,
        "sample.cwk"
    );
    // The document frame is sandboxed (opaque origin, no script); WebDriver may still read it.
    h.browser
        .client()
        .enter_frame(0)
        .await
        .expect("enter the document frame");
    let text = h
        .browser
        .wait_js(
            "return document.body && document.body.innerText",
            "the document's text",
        )
        .await;
    h.browser
        .client()
        .enter_parent_frame()
        .await
        .expect("leave the frame");
    assert!(
        text.as_str().unwrap().contains("A sample ClarisWorks document"),
        "{text}"
    );
    h.finish().await;
}
