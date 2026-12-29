use super::tests::{fixture, get, red_pict, LETTER};
use crate::serve::test_root::support::pict::embedded;
use crate::serve::test_root::support::{document, text_frame, TextFrameSpec};

#[test]
fn markdown_tab_shows_escaped_text_and_links_the_file() {
    let (_root, app) = fixture("routes-markdown");
    let (status, body, _) = get(&app, &format!("/file?{LETTER}&tab=markdown"));
    assert_eq!(status, 200);
    assert!(body.contains("data-tab=\"8\""), "{body}");
    assert!(body.contains("Hello \\&lt;world&gt; &amp; friends"), "{body}");
    assert!(
        body.contains("<article class=\"md-preview\"><p>Hello &lt;world&gt; &amp; friends</p>"),
        "{body}"
    );
    assert!(!body.contains("<world>"), "document text never becomes markup");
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

/// A letter whose embedded red picture no text shows (so the Markdown links it).
fn illustrated() -> Vec<u8> {
    let mut chunk = b"Look <b>here</b>".to_vec();
    chunk.push(0);
    let mut bytes = document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))]);
    bytes.extend(embedded(&red_pict()));
    bytes
}

#[test]
fn markdown_tab_shows_pictures_served_by_the_viewer() {
    let (root, app) = fixture("routes-md-pictures");
    root.file("Pics/Red.cwk", &illustrated());
    let (status, body, _) = get(&app, "/file?p=Pics%2FRed.cwk&tab=markdown");
    assert_eq!(status, 200);
    let src = "/asset?p=Pics%2FRed.cwk&amp;step=markdown&amp;enc=auto&amp;name=Red-picture-1.png";
    assert!(
        body.contains(&format!("<img src=\"{src}\" alt=\"picture 1\"")),
        "{body}"
    );
    assert!(body.contains("Look &lt;b&gt;here&lt;/b&gt;"), "{body}");
    assert!(
        body.contains("href=\"/mdzip?p=Pics%2FRed.cwk&amp;enc=auto\""),
        "{body}"
    );
    let (status, _, picture) = get(&app, &src.replace("&amp;", "&"));
    assert_eq!((status, picture.content_type.as_str()), (200, "image/png"));
    assert!(picture.body.starts_with(b"\x89PNG"));
}

#[test]
fn mdzip_holds_the_markdown_and_its_pictures() {
    let (root, app) = fixture("routes-mdzip");
    root.file("Pics/Red.cwk", &illustrated());
    let (status, _, response) = get(&app, "/mdzip?p=Pics%2FRed.cwk");
    assert_eq!((status, response.content_type.as_str()), (200, "application/zip"));
    assert!(response
        .headers
        .iter()
        .any(|(k, v)| k == "Content-Disposition" && v == "attachment; filename*=UTF-8''Red.zip"));
    let zip = &response.body;
    assert!(zip.starts_with(b"PK\x03\x04"));
    let has = |needle: &[u8]| zip.windows(needle.len()).any(|w| w == needle);
    assert!(has(b"Red.md") && has(b"pictures/Red-picture-1.png") && has(b"](pictures/Red-picture-1.png)"));
    assert_eq!(get(&app, "/mdzip?p=missing.cwk").0, 404);
}
