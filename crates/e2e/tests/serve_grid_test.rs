//! `cwk serve`'s page grid, pager and `?page=N` in headless Chrome (ADR 0065): one cell per
//! page with lazy thumbnails, click and the keys (g, arrows, `Home`, `End`, `PageDown`, `Enter`, `Esc`,
//! n, p), the page in the address, a page past the end clamped with a notice.

#[path = "common/serve_pages.rs"]
mod serve_pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use serde_json::json;
use serve_pages::Served;
use thirtyfour::{By, Key};

const GRID_OPEN: &str = r#"return !document.getElementById("grid").hidden"#;
const GRID_SHUT: &str = r#"return document.getElementById("grid").hidden"#;
const FOCUSED: &str = r#"return Number(document.activeElement.getAttribute("data-page"))"#;

#[tokio::test]
async fn the_grid_opens_pages_by_click_and_keys_and_keeps_the_page_in_the_url() {
    let Some(s) = Served::start("serve-grid").await else {
        return;
    };
    s.size(1280, 900).await;
    s.open("p=long.cwk").await;
    let count = s.count().await;
    assert!(count > 2, "{count} pages");

    s.browser.click("#grid-button").await;
    s.wait(GRID_OPEN, "the grid").await;
    let cells = s
        .js(r##"return document.querySelectorAll("#grid button[data-page]").length"##)
        .await;
    assert_eq!(cells, json!(count));
    let numbers = s
        .js(r##"return [...document.querySelectorAll("#grid .num")].slice(0, 3).map((n) => n.textContent)"##)
        .await;
    assert_eq!(numbers, json!(["1", "2", "3"]));
    // Thumbnails are the server's /page.svg, drawn as blob: images when their cell is seen.
    s.wait(r#"const i = document.querySelector('#grid img.thumb'); return i.src.startsWith("blob:") && i.complete && i.naturalWidth > 0"#, "the first thumbnail")
        .await;
    s.shot("cwk-serve-grid").await;

    s.browser.click(r#"#grid button[data-page="3"]"#).await;
    s.wait(GRID_SHUT, "a click opens the page").await;
    assert_eq!(
        s.where_now().await,
        json!({"url": "3", "input": "3", "frame": "#page-3"})
    );
    // The frame really scrolled to page 3 (WebDriver may look inside the sandboxed frame).
    let frame = s
        .browser
        .client()
        .find(By::Css("iframe.document"))
        .await
        .expect("the frame");
    frame.enter_frame().await.expect("enter the frame");
    s.wait(r#"const p = document.getElementById("page-3"); return p && Math.abs(p.getBoundingClientRect().top) < 5"#, "page 3 at the top of the frame")
        .await;
    s.browser
        .client()
        .enter_parent_frame()
        .await
        .expect("leave the frame");

    // Keys: g opens the grid on the current page; Home, End, arrows, PageDown move; Enter opens.
    s.key("g").await;
    s.wait(GRID_OPEN, "g opens the grid").await;
    assert_eq!(s.js(FOCUSED).await, json!(3));
    s.press(&Key::End.value().to_string()).await;
    assert_eq!(s.js(FOCUSED).await, json!(count));
    s.press(&Key::Home.value().to_string()).await;
    assert_eq!(s.js(FOCUSED).await, json!(1));
    s.press(&Key::Right.value().to_string()).await;
    assert_eq!(s.js(FOCUSED).await, json!(2));
    s.press(&Key::PageDown.value().to_string()).await;
    let down = s.js(FOCUSED).await.as_u64().unwrap();
    assert!(down > 2 && down <= count, "PageDown went to {down}");
    s.press(&Key::Left.value().to_string()).await;
    let chosen = down - 1;
    s.press(&Key::Enter.value().to_string()).await;
    s.wait(GRID_SHUT, "Enter opens the page").await;
    assert_eq!(s.where_now().await["url"], json!(chosen.to_string()));

    // Esc leaves the grid and stays on the file page (app.js's Esc would go to the index).
    s.key("g").await;
    s.wait(GRID_OPEN, "g again").await;
    s.press(&Key::Escape.value().to_string()).await;
    s.wait(GRID_SHUT, "Esc closes the grid").await;
    assert_eq!(s.js("return location.pathname").await, json!("/file"));

    // n and p step through the pages; page 1 drops ?page.
    s.key("p").await;
    s.wait(
        &format!(
            r#"return document.getElementById("page-input").value === "{}""#,
            chosen - 1
        ),
        "p",
    )
    .await;
    s.key("n").await;
    s.key("n").await;
    s.wait(
        &format!(
            r#"return new URL(location.href).searchParams.get("page") === "{}""#,
            chosen + 1
        ),
        "n n",
    )
    .await;
    s.key("g").await;
    s.wait(GRID_OPEN, "the grid").await;
    s.press(&Key::Home.value().to_string()).await;
    s.press(&Key::Enter.value().to_string()).await;
    s.wait(
        r#"return !new URL(location.href).searchParams.has("page")"#,
        "page 1: no ?page",
    )
    .await;
    s.finish().await;
}

#[tokio::test]
async fn page_in_the_url_is_honoured_clamped_and_kept_across_tabs() {
    let Some(s) = Served::start("serve-page-url").await else {
        return;
    };
    s.open("p=long.cwk&page=2").await;
    s.count().await;
    assert_eq!(
        s.where_now().await,
        json!({"url": "2", "input": "2", "frame": "#page-2"})
    );

    s.open("p=long.cwk&page=999").await;
    let count = s.count().await;
    s.wait(
        r#"return !document.getElementById("page-note").hidden"#,
        "the notice",
    )
    .await;
    let note = s
        .js(r#"return document.getElementById("page-note").textContent"#)
        .await;
    assert!(
        note.as_str().unwrap().contains("page 999 is past the end"),
        "{note}"
    );
    let at = s.where_now().await;
    assert_eq!(at["url"], json!(count.to_string()));
    assert_eq!(at["frame"], json!(format!("#page-{count}")));
    s.shot("cwk-serve-grid-clamped").await;

    // A cell picked from another tab opens the document tab at that page.
    s.open("p=long.cwk&tab=text").await;
    s.key("g").await;
    s.wait(GRID_OPEN, "the grid over the text tab").await;
    s.browser.click(r#"#grid button[data-page="2"]"#).await;
    s.wait(
        r#"return document.querySelector("iframe.document") !== null"#,
        "the document tab",
    )
    .await;
    s.count().await;
    assert_eq!(
        s.where_now().await,
        json!({"url": "2", "input": "2", "frame": "#page-2"})
    );
    // The PDF tab link carries the page.
    let pdf = s
        .js(r#"return document.querySelector('nav.tabs a[data-tab-name="pdf"]').href"#)
        .await;
    assert!(pdf.as_str().unwrap().contains("page=2"), "{pdf}");
    s.finish().await;
}
