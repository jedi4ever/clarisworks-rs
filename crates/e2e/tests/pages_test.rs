//! The page grid and the page in the address (ADR 0060): the grid has one cell per page, a
//! click opens that page and the URL follows; `?page=N` opens page N (clamped past the end).

#[path = "common/pages.rs"]
mod pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use e2e::Harness;
use pages::{open_long, pager_count, where_now};

#[tokio::test]
async fn the_grid_has_a_cell_per_page_and_a_click_opens_that_page_and_sets_the_url() {
    let Some(h) = Harness::start("grid-click", |site| {
        site.file("long.cwk", synthetic::long_letter())
    })
    .await
    else {
        return;
    };
    open_long(&h, "").await;
    let pages = pager_count(&h).await;
    assert!(pages >= 3, "{pages} pages");
    h.browser.click("#grid-button").await;
    let cells = h
        .browser
        .wait_js(r#"const g = document.getElementById("grid"); return !g.hidden && g.querySelectorAll("button[data-page]").length"#, "the grid")
        .await;
    assert_eq!(cells, pages);
    assert_eq!(
        h.browser
            .js(r#"return document.getElementById("content").hidden"#)
            .await,
        true
    );
    // Thumbnails are SVG images drawn by the worker, from blob: URLs.
    h.browser
        .wait_js(r#"const img = document.querySelector('#grid button[data-page="1"] img'); return img.src.startsWith("blob:") && img.complete && img.naturalWidth > 0"#, "the first thumbnail")
        .await;
    h.browser.click(r#"#grid button[data-page="3"]"#).await;
    h.browser
        .wait_js(
            r#"return document.getElementById("grid").hidden"#,
            "the grid closed",
        )
        .await;
    let now = where_now(&h).await;
    assert_eq!(
        now,
        serde_json::json!({"url": "3", "input": "3", "frame": "#page-3"})
    );
    // The frame scrolled to page 3 (its top at the frame's top).
    let frame = h
        .browser
        .client()
        .find(thirtyfour::By::Css("iframe.document"))
        .await
        .expect("frame");
    frame.enter_frame().await.expect("enter the document frame");
    // (WebDriver runs its scripts there although the sandbox runs none of the page's.)
    let top = h
        .browser
        .js("return window.scrollY > 0 && document.getElementById('page-3').getBoundingClientRect().top")
        .await;
    h.browser.client().enter_parent_frame().await.expect("back");
    assert!(top.as_f64().is_some_and(|t| t.abs() < 2.0), "page 3's top: {top}");
    let src = h
        .browser
        .js("return new URL(location.href).searchParams.get('src')")
        .await;
    assert_eq!(src, h.site.url("/files/long.cwk"), "src stays in the address");
    h.finish().await;
}

#[tokio::test]
async fn a_url_page_opens_that_page_and_a_page_past_the_end_is_clamped_with_a_notice() {
    let Some(h) = Harness::start("grid-url", |site| site.file("long.cwk", synthetic::long_letter())).await
    else {
        return;
    };
    open_long(&h, "&page=2").await;
    h.browser.wait_js(r##"const f = document.querySelector("iframe.document"); return f && f.getAttribute("src").endsWith("#page-2")"##, "page 2").await;
    assert_eq!(where_now(&h).await["url"], "2");
    open_long(&h, "&page=999").await;
    let pages = pager_count(&h).await;
    let note = h
        .browser
        .wait_js(
            r#"const n = document.getElementById("page-note"); return !n.hidden && n.textContent"#,
            "the notice",
        )
        .await;
    assert!(
        note.as_str().unwrap().contains("page 999 is past the end"),
        "{note}"
    );
    let now = where_now(&h).await;
    assert_eq!(now["url"], pages.to_string());
    assert_eq!(now["frame"], format!("#page-{pages}"));
    // The PDF view opens at the page too.
    open_long(&h, "&view=pdf&page=2").await;
    h.browser
        .wait_js(r##"const o = document.querySelector("object.pdf"); return o && o.getAttribute("data").endsWith("#page=2")"##, "the PDF at page 2")
        .await;
    h.finish().await;
}
