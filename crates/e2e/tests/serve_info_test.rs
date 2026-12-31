//! `cwk serve`'s info pane in headless Chrome (ADR 0065): `i` opens it with the web viewer's
//! facts (kind, pages), a Media thumbnail per picture linking to the picture route, page
//! thumbnails that jump to their page, and `Esc` closes it; on a narrow screen it lies over
//! the page.

#[path = "common/serve_pages.rs"]
mod serve_pages;
#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;
#[path = "common/synthetic.rs"]
mod synthetic;

use serde_json::json;
use serve_pages::Served;
use thirtyfour::Key;

const PANE_OPEN: &str = r##"return !document.getElementById("info-pane").hidden && document.querySelector("#info-pane table.facts") !== null"##;
const FACTS: &str = r##"return Object.fromEntries([...document.querySelectorAll("#info-pane table.facts tr")].map((r) => [r.cells[0].textContent, r.cells[1].textContent]))"##;

#[tokio::test]
async fn the_info_pane_shows_facts_media_and_pages() {
    let Some(s) = Served::start("serve-info").await else {
        return;
    };
    s.size(1280, 900).await;
    s.open("p=long.cwk").await;
    let count = s.count().await;
    s.key("i").await;
    s.wait(PANE_OPEN, "i opens the pane").await;
    let facts = s.js(FACTS).await;
    assert_eq!(facts["kind"], json!("word processing"));
    assert_eq!(facts["pages"], json!(count.to_string()));
    assert_eq!(facts["saved by"], json!("AppleWorks 6"));
    assert!(
        facts["file size"].as_str().unwrap().ends_with(" bytes)"),
        "{facts}"
    );
    let pages = s
        .js(r##"return document.querySelectorAll("#info-pane .pane-pages button[data-page]").length"##)
        .await;
    assert_eq!(pages, json!(count));
    assert_eq!(
        s.js(r#"return document.body.classList.contains("pane-open")"#)
            .await,
        json!(true)
    );
    // Regression: a left-out note once showed as the text "null" above the page thumbnails.
    let text = s
        .js(r#"return document.getElementById("info-pane").innerText"#)
        .await;
    assert!(!text.as_str().unwrap().contains("null"), "{text}");
    s.shot("cwk-serve-info").await;

    // A page thumbnail in the pane jumps to its page; the pane stays open.
    s.browser
        .click(r#"#info-pane .pane-pages button[data-page="2"]"#)
        .await;
    s.wait(
        r#"return new URL(location.href).searchParams.get("page") === "2""#,
        "the pane's page 2",
    )
    .await;
    assert_eq!(s.where_now().await["frame"], json!("#page-2"));

    s.key(&Key::Escape.value().to_string()).await;
    s.wait(
        r#"return document.getElementById("info-pane").hidden"#,
        "Esc closes the pane",
    )
    .await;
    assert_eq!(s.js("return location.pathname").await, json!("/file"));
    s.browser.click("#info-button").await;
    s.wait(PANE_OPEN, "the button opens it").await;
    s.browser.click(r#"#info-pane [data-nav="close-pane"]"#).await;
    s.wait(
        r#"return document.getElementById("info-pane").hidden"#,
        "x closes it",
    )
    .await;

    // A painting: one Media thumbnail, the pictures tab's PNG from the /asset route.
    s.open("p=paint.cwk").await;
    s.key("i").await;
    s.wait(PANE_OPEN, "the painting's pane").await;
    let media = s
        .wait(
            r##"const f = [...document.querySelectorAll("#info-pane figure.media")];
            const img = f.length && f[0].querySelector("img.thumb");
            return img && img.complete && img.naturalWidth > 0 && { count: f.length, src: img.getAttribute("src"),
                link: f[0].querySelector("a").getAttribute("href"), save: f[0].querySelector("a.save").getAttribute("download") }"##,
            "the media thumbnail",
        )
        .await;
    assert!(media["count"].as_u64().unwrap() >= 1, "{media}");
    let src = media["src"].as_str().unwrap();
    assert!(src.starts_with("/asset?p=paint.cwk&step=pictures&name="), "{src}");
    assert_eq!(media["link"], media["src"]);
    let saved = std::path::Path::new(media["save"].as_str().unwrap()).extension();
    assert_eq!(saved.and_then(|e| e.to_str()), Some("png"), "{media}");
    assert_eq!(s.js(FACTS).await["kind"], json!("painting"));
    s.shot("cwk-serve-info-media").await;

    // Narrow: the pane lies over the page instead of narrowing it.
    s.size(600, 900).await;
    let main = s
        .js(r#"return getComputedStyle(document.querySelector("main")).marginRight"#)
        .await;
    assert_eq!(main, json!("0px"));
    s.shot("cwk-serve-info-narrow").await;
    s.finish().await;
}

#[tokio::test]
async fn the_help_lists_the_new_keys() {
    let Some(s) = Served::start("serve-help").await else {
        return;
    };
    s.open("p=sheet.cwk").await;
    s.key("?").await;
    let help = s
        .wait(r#"const h = document.getElementById("help"); return h.classList.contains("open") && h.innerText"#, "the help")
        .await;
    let text = help.as_str().unwrap();
    for needle in ["all pages as a grid", "info pane", "next or previous page"] {
        assert!(text.contains(needle), "{needle}: {text}");
    }
    // With the help open, Esc closes the help, not the page.
    s.key(&Key::Escape.value().to_string()).await;
    s.wait(
        r#"return !document.getElementById("help").classList.contains("open")"#,
        "Esc closes the help",
    )
    .await;
    assert_eq!(s.js("return location.pathname").await, json!("/file"));
    s.finish().await;
}
