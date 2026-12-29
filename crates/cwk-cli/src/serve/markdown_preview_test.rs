use super::markdown_preview;

fn preview(markdown: &str) -> String {
    markdown_preview(markdown, &|name: &str| {
        (name == "a picture 1.png").then(|| "/asset?step=markdown&name=a%20picture%201.png".to_string())
    })
}

#[test]
fn renders_markdown_with_pictures_from_the_server() {
    let html = preview("# Title\n\nSome **bold** text.\n\n![picture 1](<pictures/a picture 1.png>)\n");
    assert!(html.contains("<h1>Title</h1>"), "{html}");
    assert!(html.contains("<strong>bold</strong>"));
    assert!(
        html.contains("<img src=\"/asset?step=markdown&amp;name=a%20picture%201.png\" alt=\"picture 1\""),
        "{html}"
    );
}

#[test]
fn raw_html_in_the_markdown_never_becomes_markup() {
    for raw in [
        "<script>alert(1)</script>",
        "<img src=x onerror=alert(1)>",
        "text <b onclick=\"x\">bold</b>",
        "<iframe src=\"https://e.org\"></iframe>",
        "<!-- comment --><style>body{}</style>",
    ] {
        let html = preview(raw);
        for tag in ["<script", "<img", "<b ", "<iframe", "<style", "<!--"] {
            assert!(!html.contains(tag), "{raw} gave {html}");
        }
        assert!(html.contains("&lt;"), "{raw} gave {html}");
    }
}

#[test]
fn only_web_and_mail_links_are_kept() {
    let html = preview(
        "[a](http://e.org/x) [b](mailto:m@e.org) [c](javascript:alert(1)) [d](data:text/html,x) \
         [e](file:///etc/passwd) [f](relative.html) [g](<java\tscript:x>)",
    );
    assert!(
        html.contains("<a href=\"http://e.org/x\" rel=\"noopener noreferrer\">a</a>"),
        "{html}"
    );
    assert!(html.contains("<a href=\"mailto:m@e.org\" rel=\"noopener noreferrer\">b</a>"));
    assert_eq!(html.matches("<a ").count(), 2, "{html}");
    for gone in ["javascript", "data:", "file:", "relative.html"] {
        assert!(!html.contains(gone), "{gone} in {html}");
    }
}

#[test]
fn other_images_keep_only_their_text() {
    let html =
        preview("![tracker](http://e.org/p.png) ![other](pictures/missing.png) ![x](javascript:alert(1))");
    assert!(!html.contains("<img"), "{html}");
    assert!(html.contains("tracker") && html.contains("other"), "{html}");
}
