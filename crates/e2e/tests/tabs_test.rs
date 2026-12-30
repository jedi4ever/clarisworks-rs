//! Every tab of the viewer renders for synthetic documents, without console errors.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;

/// Each tab and the element its view must show.
const TABS: [(&str, &str); 8] = [
    ("document", "iframe.document"),
    ("info", "table.facts"),
    ("text", "pre.text"),
    ("tables", "section.table table.csv"),
    ("pictures", ".grid figure img"),
    ("pdf", "object.pdf"),
    ("json", "pre.json"),
    ("markdown", "article.md-preview"),
];

/// Opens `name` from the sidebar, shows every enabled tab; returns the disabled ones.
async fn every_tab(h: &Harness, name: &str) -> Vec<String> {
    h.browser
        .js(&format!(
            r##"[...document.querySelectorAll("#files button")].find((b) => b.firstChild.textContent === {name:?}).click(); return null"##
        ))
        .await;
    synthetic::wait_opened(&h.browser, name).await;
    let mut disabled = Vec::new();
    for (tab, shows) in TABS {
        let button = format!(r#"#tabs button[data-tab="{tab}"]"#);
        if h.browser
            .js(&format!("return document.querySelector('{button}').disabled"))
            .await
            == true
        {
            disabled.push(tab.to_string());
            continue;
        }
        h.browser.click(&button).await;
        let ready = format!(
            r##"return document.querySelector('{button}').classList.contains("current")
                && document.querySelector("#content {shows}") !== null && document.getElementById("status").hidden"##
        );
        h.browser.wait_js(&ready, &format!("{name}: the {tab} tab")).await;
        let error = h
            .browser
            .js(r##"const e = document.querySelector("#content .error"); return e && e.textContent"##)
            .await;
        assert!(error.is_null(), "{name}: {tab} shows an error: {error}");
    }
    disabled
}

#[tokio::test]
async fn every_tab_renders_a_word_processing_sheet_and_painting_document_without_errors() {
    let Some(h) = Harness::start("tabs", |site| site).await else {
        return;
    };
    let dir = e2e::paths::scratch_dir("tabs");
    let paths = synthetic::write_documents(&dir);
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &paths).await;
    h.browser
        .wait_js(
            r##"return document.querySelectorAll("#files button").length === 3"##,
            "three files listed",
        )
        .await;
    assert_eq!(every_tab(&h, "sample.cwk").await, ["tables", "pictures"]);
    assert_eq!(every_tab(&h, "sheet.cwk").await, ["pictures"]);
    assert_eq!(every_tab(&h, "paint.cwk").await, ["tables"]);
    std::fs::remove_dir_all(&dir).expect("remove the scratch dir");
    h.finish().await;
}

#[tokio::test]
async fn the_number_keys_switch_tabs() {
    let Some(h) = Harness::start("tab-keys", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    h.browser.click("#try-sample").await;
    synthetic::wait_opened(&h.browser, "sample.cwk").await;
    let body = h
        .browser
        .client()
        .find(thirtyfour::By::Css("body"))
        .await
        .expect("body");
    body.send_keys("3").await.expect("key 3");
    h.browser
        .wait_js(r##"const t = document.querySelector("#content pre.text"); return t && t.textContent.includes("A sample ClarisWorks document")"##, "the text tab after key 3")
        .await;
    body.send_keys("7").await.expect("key 7");
    h.browser
        .wait_js(
            r##"return document.querySelector("#content pre.json") !== null"##,
            "the json tab after key 7",
        )
        .await;
    h.finish().await;
}

#[tokio::test]
async fn every_tab_renders_public_corpus_files_when_the_corpus_is_present() {
    let names = [
        "teacurran/drawing_6.2.9_osx.cwk",
        "teacurran/sheet_B-5.0.3_os9.cwk",
    ];
    let paths: Vec<_> = names.iter().filter_map(|n| e2e::paths::corpus_file(n)).collect();
    if paths.len() < names.len() {
        eprintln!("skipped corpus tabs: no public corpus (`make corpus`)");
        return;
    }
    let Some(h) = Harness::start("corpus-tabs", |site| site).await else {
        return;
    };
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &paths).await;
    h.browser
        .wait_js(
            r##"return document.querySelectorAll("#files button").length === 2"##,
            "two files listed",
        )
        .await;
    every_tab(&h, "drawing_6.2.9_osx.cwk").await;
    let disabled = every_tab(&h, "sheet_B-5.0.3_os9.cwk").await;
    assert!(
        !disabled.contains(&"tables".to_string()),
        "the spreadsheet has a table"
    );
    h.finish().await;
}
