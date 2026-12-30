//! `cwk serve` in headless Chrome: the index lists a folder of synthetic files, a file page
//! shows the rendered document and its text.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::serve::CwkServe;
use e2e::Browser;

#[tokio::test]
async fn cwk_serve_lists_the_files_and_renders_a_document() {
    let Some(setup) = e2e::gate::setup("cwk-serve") else {
        return;
    };
    let cwk = e2e::paths::cwk_binary()
        .expect("CWK_E2E=1 but no cwk binary: `cargo build -p cwk-cli` or set CWK_BIN");
    let root = e2e::paths::scratch_dir("serve");
    std::fs::create_dir_all(root.join("sub")).expect("sub folder");
    synthetic::write_documents(&root.join("sub"));
    std::fs::copy(e2e::paths::fixture("hello.cwk"), root.join("hello.cwk")).expect("copy hello");
    std::fs::write(root.join("notes.txt"), "not a document").expect("a non-document");
    let server = CwkServe::start(&cwk, &root);
    let browser = Browser::start(&setup).await;

    browser.goto(&server.url).await;
    let listed = browser
        .wait_js(
            r#"const files = [...document.querySelectorAll("li.file")].map((li) => li.dataset.path);
            return files.length ? files.sort() : null"#,
            "the file list",
        )
        .await;
    assert_eq!(
        listed,
        serde_json::json!(["hello.cwk", "sub/paint.cwk", "sub/sample.cwk", "sub/sheet.cwk"])
    );

    browser.click(r#"li.file[data-path="hello.cwk"] a"#).await;
    browser
        .wait_js(
            r#"return document.querySelector("iframe.document") !== null"#,
            "the document tab",
        )
        .await;
    browser
        .client()
        .enter_frame(0)
        .await
        .expect("enter the document frame");
    let text = browser
        .wait_js(
            "return document.body && document.body.innerText",
            "the rendered document",
        )
        .await;
    browser
        .client()
        .enter_parent_frame()
        .await
        .expect("leave the frame");
    assert!(
        text.as_str().unwrap().contains("Hello from ClarisWorks."),
        "{text}"
    );

    browser
        .goto(&format!("{}file?p=hello.cwk&tab=text", server.url))
        .await;
    let page = browser
        .wait_js("return document.body.innerText", "the text tab")
        .await;
    assert!(page.as_str().unwrap().contains("A second paragraph."), "{page}");
    // cwk serve has no favicon; the browser's own request for it 404s (not a page error).
    let errors: Vec<String> = browser
        .console_errors()
        .await
        .into_iter()
        .filter(|e| !e.contains("/favicon.ico "))
        .collect();
    browser.close().await;
    drop(server);
    std::fs::remove_dir_all(&root).expect("remove the scratch root");
    assert!(errors.is_empty(), "console errors: {errors:#?}");
}
