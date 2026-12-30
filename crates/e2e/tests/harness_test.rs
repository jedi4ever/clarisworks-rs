//! The harness itself: the console check is not vacuous, the site is a secure origin.

use e2e::Harness;

#[tokio::test]
async fn a_console_error_is_reported_and_the_site_is_a_secure_https_origin() {
    let Some(h) = Harness::start("harness", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    let secure = h
        .browser
        .js("return [window.isSecureContext, location.protocol]")
        .await;
    assert_eq!(secure, serde_json::json!([true, "https:"]));
    assert_eq!(h.browser.console_errors().await.len(), 0);
    h.browser.js(r#"console.error("e2e-probe"); return null"#).await;
    let errors = h.browser.console_errors().await;
    assert!(errors.iter().any(|e| e.contains("e2e-probe")), "{errors:?}");
    h.finish().await;
}
