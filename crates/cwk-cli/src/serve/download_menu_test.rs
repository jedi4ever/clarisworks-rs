use super::*;

fn view(empty_tabs: Vec<&'static str>) -> FileView {
    FileView {
        path: "a b.cwk".into(),
        tab: "document",
        encoding: "auto",
        empty_tabs,
        ..FileView::default()
    }
}

#[test]
fn lists_every_export_in_the_web_viewers_order_with_its_labels() {
    let js = std::fs::read_to_string(
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"))
            .join("../../web/src/lib/download-menu.js"),
    )
    .expect("the web viewer's download menu");
    let mut at = 0;
    for (id, label, ext) in DOWNLOADS {
        let entry = format!("{{ id: \"{id}\", label: \"{label}\", ext: \"{ext}\" }}");
        let found = js[at..]
            .find(&entry)
            .unwrap_or_else(|| panic!("{entry} in order"));
        at += found + entry.len();
    }
    assert!(js.contains(&format!("NO_TABLES = \"{NO_TABLES}\"")));
    let html = download_menu(&view(vec![]));
    let labels: Vec<&str> = html
        .split(" download>")
        .skip(1)
        .map(|s| &s[..s.find('<').unwrap()])
        .collect();
    assert_eq!(
        labels,
        [
            "PDF (.pdf)",
            "Word (.docx)",
            "Excel (.xlsx)",
            "HTML (.html)",
            "Markdown (.md)",
            "plain text (.txt)",
            "JSON (.json)"
        ]
    );
}

#[test]
fn every_entry_links_a_download_route() {
    let html = download_menu(&view(vec![]));
    for route in [
        "/pdf?p=a%20b.cwk&amp;enc=auto&amp;download=1",
        "/office?p=a%20b.cwk&amp;enc=auto&amp;format=docx",
        "/office?p=a%20b.cwk&amp;enc=auto&amp;format=xlsx",
        "/html?p=a%20b.cwk&amp;enc=auto&amp;download=1",
        "/md?p=a%20b.cwk&amp;enc=auto&amp;download=1",
        "/text?p=a%20b.cwk&amp;enc=auto&amp;download=1",
        "/json?p=a%20b.cwk&amp;download=1",
    ] {
        assert!(html.contains(&format!("href=\"{route}\"")), "{route} in {html}");
    }
    assert!(html.starts_with("<details id=\"downloads\" class=\"downloads\"><summary"));
}

#[test]
fn excel_is_disabled_with_the_reason_without_tables() {
    let html = download_menu(&view(vec!["tables"]));
    assert!(!html.contains("format=xlsx"));
    assert!(html.contains(&format!(
        "<span data-download=\"xlsx\" aria-disabled=\"true\" tabindex=\"-1\" title=\"{NO_TABLES}\">"
    )));
    assert!(html.contains("format=docx"));
    assert!(!download_menu(&view(vec!["pictures"])).contains("aria-disabled"));
}
