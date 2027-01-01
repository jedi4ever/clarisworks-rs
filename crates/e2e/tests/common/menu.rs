//! The download menu in both viewers (`#downloads`, a `<details>`): its entries, saving one
//! through it, and what a saved file of each format starts with.
// Shared by several test files; each uses only some of the helpers.
#![allow(dead_code)]

use e2e::Browser;
use serde_json::Value;

/// The labels every viewer shows, in order.
pub const LABELS: [&str; 7] = [
    "PDF (.pdf)",
    "Word (.docx)",
    "Excel (.xlsx)",
    "HTML (.html)",
    "Markdown (.md)",
    "plain text (.txt)",
    "JSON (.json)",
];

/// (id, extension) of every entry, in order.
pub const FORMATS: [(&str, &str); 7] = [
    ("pdf", "pdf"),
    ("docx", "docx"),
    ("xlsx", "xlsx"),
    ("html", "html"),
    ("markdown", "md"),
    ("text", "txt"),
    ("json", "json"),
];

/// `[{id, label, disabled, why}]` of the menu's entries (the reason is the entry's title).
pub async fn entries(browser: &Browser) -> Value {
    browser
        .js(
            r##"return [...document.querySelectorAll("#downloads [data-download]")].map((e) => ({
                id: e.dataset.download, label: e.firstChild.textContent.trim(),
                disabled: e.getAttribute("aria-disabled") === "true", why: e.getAttribute("title") || "" }))"##,
        )
        .await
}

/// Whether the menu is open, and the `data-download` of the focused entry (or null).
pub async fn state(browser: &Browser) -> Value {
    browser
        .js(r#"const d = document.getElementById("downloads");
            return { open: d.open, focus: document.activeElement.dataset.download || null,
                summary: document.activeElement === d.querySelector("summary") }"#)
        .await
}

/// True when the "download ▾" control is on screen (laid out, not hidden).
pub async fn visible(browser: &Browser) -> bool {
    browser
        .js(r##"const s = document.querySelector("#downloads > summary"); const r = s && s.getBoundingClientRect();
            return Boolean(r && r.width > 0 && r.height > 0 && s.textContent.startsWith("download ▾"))"##)
        .await
        .as_bool()
        .unwrap_or(false)
}

/// Opens the menu with a click on its summary (when shut) and saves entry `id` as `name`.
pub async fn save(browser: &Browser, id: &str, name: &str) -> Vec<u8> {
    if !browser
        .js("return document.getElementById('downloads').open")
        .await
        .as_bool()
        .unwrap_or(false)
    {
        browser.click("#downloads > summary").await;
    }
    browser
        .download(&format!(r#"#downloads [data-download="{id}"]"#), name)
        .await
}

/// Waits for the browser to finish saving `name` (started by a key, not a click) and reads it.
pub async fn saved(browser: &Browser, name: &str) -> Vec<u8> {
    let path = browser.downloads.join(name);
    for _ in 0..300 {
        let partial = std::fs::read_dir(&browser.downloads).is_ok_and(|d| {
            d.flatten()
                .any(|e| e.path().extension().is_some_and(|x| x == "crdownload"))
        });
        if path.is_file() && !partial {
            return std::fs::read(&path).expect("read the download");
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("no download {name}");
}

/// Saves a screenshot `<name>.png` into `CWK_E2E_SHOTS` when that is set (the docs' images).
pub async fn shot(browser: &Browser, name: &str) {
    let Some(dir) = std::env::var_os("CWK_E2E_SHOTS") else {
        return;
    };
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    let path = std::path::PathBuf::from(dir).join(format!("{name}.png"));
    browser.client().screenshot(&path).await.expect("screenshot");
    eprintln!("saved {}", path.display());
}

/// Fails unless `bytes` look like a file of extension `ext` holding `text` (when a text).
pub fn check(ext: &str, bytes: &[u8], text: &str) {
    assert!(!bytes.is_empty(), "{ext}: empty");
    let has = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
    match ext {
        "pdf" => assert!(bytes.starts_with(b"%PDF-") && has(b"%%EOF"), "pdf"),
        "docx" => assert!(
            bytes.starts_with(b"PK\x03\x04") && has(b"word/document.xml"),
            "docx"
        ),
        "xlsx" => assert!(
            bytes.starts_with(b"PK\x03\x04") && has(b"xl/workbook.xml"),
            "xlsx"
        ),
        "html" => assert!(has(b"<html") && has(text.as_bytes()), "html"),
        "json" => {
            serde_json::from_slice::<Value>(bytes).expect("json: parses");
        }
        _ => assert!(has(text.as_bytes()), "{ext}: {}", String::from_utf8_lossy(bytes)),
    }
}
