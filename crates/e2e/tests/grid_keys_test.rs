//! The page grid's keys and kinds (ADR 0060): g, arrows, Enter, n, p and Esc; one cell per
//! page for every kind, one per slide for a presentation.

#[path = "common/pages.rs"]
mod pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;
use pages::{open_long, pager_count, press, where_now};
use thirtyfour::Key;

#[tokio::test]
async fn keys_g_arrows_enter_n_p_and_escape_drive_the_grid_and_the_page() {
    let Some(h) = Harness::start("grid-keys", |site| {
        site.file("long.cwk", synthetic::long_letter())
    })
    .await
    else {
        return;
    };
    open_long(&h, "").await;
    pager_count(&h).await;
    h.browser.click("#title").await;
    press(&h, "g").await;
    h.browser
        .wait_js(
            r#"return !document.getElementById("grid").hidden"#,
            "g opens the grid",
        )
        .await;
    let focused = r#"return document.activeElement.getAttribute("data-page")"#;
    assert_eq!(h.browser.js(focused).await, "1");
    press(&h, &Key::Right.value().to_string()).await;
    assert_eq!(h.browser.js(focused).await, "2");
    press(&h, &Key::Enter.value().to_string()).await;
    h.browser
        .wait_js(
            r#"return document.getElementById("grid").hidden"#,
            "Enter opened a page",
        )
        .await;
    h.browser
        .wait_js(
            r#"return new URL(location.href).searchParams.get("page") === "2""#,
            "page 2 in the URL",
        )
        .await;
    h.browser.click("#title").await;
    press(&h, "n").await;
    h.browser
        .wait_js(
            r#"return document.getElementById("page-input").value === "3""#,
            "n: page 3",
        )
        .await;
    press(&h, "p").await;
    h.browser
        .wait_js(
            r#"return document.getElementById("page-input").value === "2""#,
            "p: page 2",
        )
        .await;
    assert_eq!(where_now(&h).await["frame"], "#page-2");
    press(&h, "g").await;
    h.browser
        .wait_js(
            r#"return !document.getElementById("grid").hidden"#,
            "the grid again",
        )
        .await;
    assert_eq!(
        h.browser.js(focused).await,
        "2",
        "the grid focuses the current page"
    );
    press(&h, &Key::Escape.value().to_string()).await;
    h.browser
        .wait_js(
            r#"return document.getElementById("grid").hidden && !document.getElementById("content").hidden"#,
            "Esc closes the grid",
        )
        .await;
    h.finish().await;
}

#[tokio::test]
async fn the_sample_has_one_cell_and_a_presentation_one_cell_per_slide() {
    let Some(h) = Harness::start("grid-kinds", |site| site).await else {
        return;
    };
    let dir = e2e::paths::scratch_dir("grid-kinds");
    let slides = std::fs::read(e2e::paths::fixture("presentations/pres-two-slides.cwk")).expect("fixture");
    let mut paths = synthetic::write_documents(&dir);
    paths.extend(synthetic::write_files(&dir, vec![("slides.cwk", slides)]));
    h.open_viewer("").await;
    synthetic::upload(&h.browser, &paths).await;
    h.browser
        .wait_js(
            r##"return document.querySelectorAll("#files button").length === 4"##,
            "four files",
        )
        .await;
    for (name, cells, noun) in [
        ("sample.cwk", 1, "page"),
        ("sheet.cwk", 1, "page"),
        ("paint.cwk", 1, "page"),
        ("slides.cwk", 2, "slide"),
    ] {
        let open = format!(
            r##"[...document.querySelectorAll("#files button")].find((b) => b.firstChild.textContent === {name:?}).click(); return null"##
        );
        h.browser.js(&open).await;
        synthetic::wait_opened(&h.browser, name).await;
        h.browser.click("#grid-button").await;
        let count = h
            .browser
            .wait_js(r#"const g = document.getElementById("grid"); return !g.hidden && g.querySelectorAll("button[data-page]").length"#, name)
            .await;
        assert_eq!(count, cells, "{name}");
        let label = h
            .browser
            .js(r##"return document.querySelector("#grid button").getAttribute("aria-label")"##)
            .await;
        assert_eq!(label, format!("{noun} 1"), "{name}");
        h.browser.click("#grid-button").await;
        h.browser
            .wait_js(r#"return document.getElementById("grid").hidden"#, "closed")
            .await;
    }
    std::fs::remove_dir_all(&dir).expect("remove the scratch dir");
    h.finish().await;
}
