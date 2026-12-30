//! The page grid and info pane on a narrow screen (ADR 0060): the pane lies over the page
//! instead of narrowing it, and the grid still fits; embedded, the grid focuses the URL's
//! page. With `CWK_E2E_SHOTS=<dir>` the tests also save screenshots of the grid, the pane, the
//! narrow layout and embed mode there (synthetic files and, when present, public corpus files
//! only) for a person to look at.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;
use std::path::PathBuf;

/// Saves a screenshot as `<CWK_E2E_SHOTS>/<name>.png` when that variable is set.
async fn shot(h: &Harness, name: &str) {
    let Some(dir) = std::env::var_os("CWK_E2E_SHOTS") else {
        return;
    };
    // Let the thumbnails finish drawing first.
    h.browser
        .wait_js(
            r#"return [...document.querySelectorAll("img.thumb")].filter((i) => i.getBoundingClientRect().top < innerHeight).every((i) => i.complete && i.src)"#,
            "the visible thumbnails",
        )
        .await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let path = PathBuf::from(dir).join(format!("{name}.png"));
    h.browser.client().screenshot(&path).await.expect("screenshot");
    eprintln!("saved {}", path.display());
}

async fn size(h: &Harness, width: u32, height: u32) {
    h.browser
        .client()
        .set_window_rect(0, 0, width, height)
        .await
        .expect("window size");
}

async fn open(h: &Harness, name: &str) {
    let script = format!(
        r##"[...document.querySelectorAll("#files button")].find((b) => b.firstChild.textContent === {name:?}).click(); return null"##
    );
    h.browser.js(&script).await;
    synthetic::wait_opened(&h.browser, name).await;
}

#[tokio::test]
async fn on_a_narrow_screen_the_info_pane_lies_over_the_page() {
    let Some(h) = Harness::start("narrow", |site| site.file("long.cwk", synthetic::long_letter())).await
    else {
        return;
    };
    let dir = e2e::paths::scratch_dir("narrow");
    let slides = std::fs::read(e2e::paths::fixture("presentations/pres-two-slides.cwk")).expect("fixture");
    let mut files = vec![
        ("long.cwk", synthetic::long_letter()),
        ("paint.cwk", synthetic::painting_document()),
        ("slides.cwk", slides),
    ];
    for corpus in [
        "teacurran/alice_6.2.9_osx.cwk",
        "infinite-mac/ClarisWorks Stationery__Two-Fold 2",
    ] {
        if let Some(path) = e2e::paths::corpus_file(corpus) {
            files.push((
                corpus.rsplit('/').next().unwrap(),
                std::fs::read(path).expect("corpus file"),
            ));
        }
    }
    let paths = synthetic::write_files(&dir, files);
    size(&h, 1280, 900).await;
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &paths).await;
    let listed = paths.len();
    h.browser
        .wait_js(
            &format!(r##"return document.querySelectorAll("#files button").length === {listed}"##),
            "the files",
        )
        .await;
    let big = if listed > 3 {
        "alice_6.2.9_osx.cwk"
    } else {
        "long.cwk"
    };
    open(&h, big).await;
    h.browser.click("#grid-button").await;
    h.browser
        .wait_js(r#"return !document.getElementById("grid").hidden"#, "the grid")
        .await;
    shot(&h, "cwk-viewer-grid").await;
    open(&h, "slides.cwk").await;
    h.browser.click("#grid-button").await;
    shot(&h, "cwk-viewer-grid-slides").await;
    h.browser.click("#grid-button").await;
    let pictures = if listed > 4 {
        "ClarisWorks Stationery__Two-Fold 2"
    } else {
        "paint.cwk"
    };
    open(&h, pictures).await;
    h.browser.click("#info-button").await;
    h.browser
        .wait_js(
            r##"return document.querySelector("#info-pane table.facts") !== null"##,
            "the pane",
        )
        .await;
    // Wide: the page makes room for the pane.
    let wide = h
        .browser
        .js(r#"return parseFloat(getComputedStyle(document.querySelector("main")).marginRight)"#)
        .await;
    assert!(wide.as_f64().unwrap() > 200.0, "{wide}");
    shot(&h, "cwk-viewer-info").await;
    h.browser
        .js(r##"document.querySelector("#info-pane h3").scrollIntoView(); return null"##)
        .await;
    shot(&h, "cwk-viewer-info-media").await;
    size(&h, 420, 860).await;
    let narrow = h
        .browser
        .wait_js(
            r#"const pane = document.getElementById("info-pane").getBoundingClientRect();
            const margin = parseFloat(getComputedStyle(document.querySelector("main")).marginRight);
            return margin === 0 && pane.width < innerWidth && pane.right <= innerWidth + 1 && { width: pane.width, inner: innerWidth }"#,
            "the pane over the page",
        )
        .await;
    assert!(narrow["width"].as_f64().unwrap() > 200.0, "{narrow}");
    shot(&h, "cwk-viewer-info-narrow").await;
    h.browser.click(r#"#info-pane [data-nav="close-pane"]"#).await;
    open(&h, big).await;
    h.browser.click("#grid-button").await;
    let fits = h
        .browser
        .wait_js(r##"const g = document.getElementById("grid"); return !g.hidden && g.scrollWidth <= innerWidth && document.querySelectorAll("#grid button").length"##, "the narrow grid")
        .await;
    assert!(fits.as_u64().unwrap() >= 1);
    shot(&h, "cwk-viewer-grid-narrow").await;
    std::fs::remove_dir_all(&dir).expect("remove the scratch dir");
    h.finish().await;
}

#[tokio::test]
async fn embedded_with_a_page_the_grid_focuses_that_page() {
    let Some(h) = Harness::start("grid-embed", |site| {
        site.file("long.cwk", synthetic::long_letter())
    })
    .await
    else {
        return;
    };
    size(&h, 900, 640).await;
    let src = e2e::http::encode(&h.site.url("/files/long.cwk"));
    h.open_viewer(&format!("?embed=1&page=2&src={src}")).await;
    synthetic::wait_opened(&h.browser, "long.cwk").await;
    h.browser.click("#grid-button").await;
    h.browser
        .wait_js(
            r#"return document.activeElement.getAttribute("data-page") === "2""#,
            "page 2 focused",
        )
        .await;
    shot(&h, "cwk-viewer-grid-embed").await;
    h.finish().await;
}
