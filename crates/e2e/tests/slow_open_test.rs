//! A slow worker (a loaded CI runner): the viewer shows a file's name and tabs as soon as it
//! is chosen, but its grid and info buttons stay disabled until the worker has opened it. A
//! click on a disabled button does nothing, so the tests' "opened" wait must mean the buttons
//! work (the narrow-screen test once clicked the info button too early and timed out on CI).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;

/// Every message to the worker arrives `ms` later: opening a file takes at least that long.
async fn slow_worker(h: &Harness, ms: u32) {
    h.browser
        .js(&format!(
            r"const send = Worker.prototype.postMessage;
            Worker.prototype.postMessage = function (...args) {{ setTimeout(() => send.apply(this, args), {ms}); }};
            return null"
        ))
        .await;
}

#[tokio::test]
async fn with_a_slow_worker_the_info_button_works_once_the_file_counts_as_opened() {
    let Some(h) = Harness::start("slow-open", |site| {
        site.file("paint.cwk", synthetic::painting_document())
    })
    .await
    else {
        return;
    };
    let dir = e2e::paths::scratch_dir("slow-open");
    let paths = synthetic::write_documents(&dir);
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &paths).await;
    synthetic::wait_opened(&h.browser, "paint.cwk").await;
    slow_worker(&h, 1500).await;
    h.browser
        .js(r##"[...document.querySelectorAll("#files button")].find((b) => b.firstChild.textContent === "sample.cwk").click(); return null"##)
        .await;
    synthetic::wait_opened(&h.browser, "sample.cwk").await;
    let disabled = h
        .browser
        .js(r#"return document.getElementById("info-button").disabled"#)
        .await;
    assert_eq!(disabled, false, "opened, but the info button is still disabled");
    h.browser.click("#info-button").await;
    h.browser
        .wait_js(
            r##"return document.querySelector("#info-pane table.facts") !== null"##,
            "the pane",
        )
        .await;
    std::fs::remove_dir_all(&dir).expect("remove the scratch dir");
    h.finish().await;
}
