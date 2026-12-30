//! The keyboard help overlay. Regression (fixed in 2ab4992): opened with the `? keys` link,
//! it did not close again, because `#help:target` stayed on after the close.

use e2e::Harness;
use thirtyfour::Key;

// What the reader sees: the overlay drawn or not (the old bug kept it drawn by `:target`).
const OPEN: &str = r#"return getComputedStyle(document.getElementById("help")).display !== "none""#;
const CLOSED: &str = r#"return getComputedStyle(document.getElementById("help")).display === "none""#;

/// Opens the help with the `? keys` link, closes it with `close`, and checks it is gone.
async fn open_by_link_then(test: &str, close: impl AsyncFnOnce(&Harness)) {
    let Some(h) = Harness::start(test, |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    h.browser.wait_js(CLOSED, "the help hidden at first").await;
    h.browser.click("#help-link").await;
    h.browser.wait_js(OPEN, "the help open after the link").await;
    close(&h).await;
    h.browser.wait_js(CLOSED, "the help closed again").await;
    // It opens again after closing, and the address has no #help left that would reopen it.
    assert_eq!(h.browser.js("return location.hash").await, "");
    h.browser.click("#help-link").await;
    h.browser.wait_js(OPEN, "the help open a second time").await;
    h.finish().await;
}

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
async fn help_opened_by_the_link_closes_with_its_close_link() {
    open_by_link_then("help-close-link", async |h| {
        h.browser.click(r#"#help [data-nav="close-help"]"#).await;
    })
    .await;
}

#[tokio::test]
async fn help_opened_by_the_link_closes_with_escape() {
    open_by_link_then("help-escape", async |h| {
        key(h, &Key::Escape.value().to_string()).await;
    })
    .await;
}

#[tokio::test]
async fn help_opened_by_the_link_closes_with_the_question_mark_key() {
    open_by_link_then("help-question-mark", async |h| key(h, "?").await).await;
}

#[tokio::test]
async fn help_opened_by_the_link_closes_with_a_click_on_the_backdrop() {
    open_by_link_then("help-backdrop", async |h| {
        // A real pointer click at the viewport's top-left corner: the backdrop, not the box.
        let click = h.browser.client().action_chain().move_to(5, 5).click();
        click.perform().await.expect("click the backdrop");
    })
    .await;
}

#[tokio::test]
async fn the_question_mark_key_opens_and_closes_the_help() {
    let Some(h) = Harness::start("help-keys", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    key(&h, "?").await;
    h.browser.wait_js(OPEN, "the help open after ?").await;
    key(&h, "?").await;
    h.browser.wait_js(CLOSED, "the help closed after ? again").await;
    h.finish().await;
}
