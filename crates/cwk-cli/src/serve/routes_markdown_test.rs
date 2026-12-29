use super::tests::{fixture, get, LETTER};

#[test]
fn markdown_tab_shows_escaped_text_and_links_the_file() {
    let (_root, app) = fixture("routes-markdown");
    let (status, body, _) = get(&app, &format!("/file?{LETTER}&tab=markdown"));
    assert_eq!(status, 200);
    assert!(body.contains("data-tab=\"8\""), "{body}");
    assert!(body.contains("Hello \\&lt;world&gt; &amp; friends"), "{body}");
    assert!(body.contains("<a href=\"/md?p=Letters%2FHello%20%3Cyou%3E.cwk&amp;enc=auto&amp;download=1\">"));
}

#[test]
fn md_route_serves_utf8_markdown_as_an_attachment() {
    let (_root, app) = fixture("routes-md");
    let (status, body, response) = get(&app, &format!("/md?{LETTER}&download=1"));
    assert_eq!(status, 200);
    assert_eq!(body, "Hello \\<world> & friends\n");
    assert_eq!(response.content_type, "text/markdown; charset=utf-8");
    assert!(
        response
            .headers
            .iter()
            .any(|(k, v)| k == "Content-Disposition"
                && v == "attachment; filename*=UTF-8''Hello%20%3Cyou%3E.md")
    );
    assert_eq!(response.policy, None, "the default non-HTML policy applies");
    let sheet = get(&app, "/md?p=Sheets%2FBudget").1;
    assert_eq!(sheet, "| A |\n| --- |\n| \\<Total> |\n");
    assert_eq!(get(&app, "/md?p=missing.cwk").0, 404);
}
