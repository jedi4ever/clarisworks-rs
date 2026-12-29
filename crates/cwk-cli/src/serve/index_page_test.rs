use super::*;

fn entry(path: &str) -> Entry {
    Entry {
        path: path.into(),
        label: "AppleWorks6 \u{b7} Drawing".into(),
    }
}

fn view(total: usize, query: &str) -> IndexView<'_> {
    IndexView {
        query,
        total,
        ..IndexView::default()
    }
}

#[test]
fn search_needs_every_word() {
    assert!(matches("Letters/Big Letter.cwk", "letter big"));
    assert!(!matches("Letters/Big Letter.cwk", "letter small"));
    assert!(matches("anything", "  "));
}

#[test]
fn tree_counts_files_and_escapes_names() {
    let entries = [entry("a/<b>.cwk"), entry("a/c/d.cwk"), entry("top.cwk")];
    let html = index_page(&entries, &view(3, ""));
    assert!(
        html.contains("a/<span class=\"meta\" data-count=\"2\">2 files</span>"),
        "{html}"
    );
    assert!(html.contains("&lt;b&gt;.cwk</a>"));
    assert!(!html.contains("<b>.cwk"));
    assert!(html.contains("href=\"/file?p=a%2F%3Cb%3E.cwk\""));
    assert!(html.contains("data-path=\"a/&lt;b&gt;.cwk\""));
    assert!(html.contains("<details open data-folder=\"a/c\">"));
    assert!(html.contains("3 documents"));
}

#[test]
fn query_is_escaped_and_kept_in_links() {
    let html = index_page(&[entry("x.cwk")], &view(9, "\"><script>"));
    assert!(html.contains("value=\"&quot;&gt;&lt;script&gt;\""));
    assert!(!html.contains("<script>"));
    assert!(html.contains("1 of 9 documents"));
    assert!(html.contains("q=%22%3E%3Cscript%3E"));
}

#[test]
fn search_box_does_not_steal_the_keys() {
    let html = index_page(&[entry("x.cwk")], &view(1, ""));
    assert!(!html.contains("autofocus"));
    assert!(html.contains("id=\"q\""));
}

#[test]
fn large_trees_open_only_the_way_to_the_file() {
    let mut entries: Vec<Entry> = (0..60).map(|i| entry(&format!("other/{i}.cwk"))).collect();
    entries.push(entry("deep/er/\"x\".cwk"));
    let at = "deep/er/\"x\".cwk";
    let html = index_page(
        &entries,
        &IndexView {
            at,
            tab: "info",
            ..view(61, "")
        },
    );
    assert!(html.contains("<details data-folder=\"other\">"), "{html}");
    assert!(html.contains("<details open data-folder=\"deep\">"));
    assert!(html.contains("<details open data-folder=\"deep/er\">"));
    assert!(
        html.contains("<li class=\"file selected\" id=\"current\" data-path=\"deep/er/&quot;x&quot;.cwk\">")
    );
    assert_eq!(html.matches("id=\"current\"").count(), 1);
    assert!(html.contains("<input type=\"hidden\" name=\"tab\" value=\"info\">"));
    assert!(html.contains("href=\"/file?p=other%2F0.cwk&amp;tab=info\""));
}
