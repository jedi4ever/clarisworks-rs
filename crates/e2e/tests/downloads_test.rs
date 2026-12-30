//! Downloads are real files: the PDF link saves a non-empty PDF, the text and Markdown
//! links save the document's text (read from the browser's download folder).

use e2e::Harness;

async fn open_sample_tab(h: &Harness, tab: &str, shows: &str) {
    h.browser
        .click(&format!(r#"#tabs button[data-tab="{tab}"]"#))
        .await;
    let script = format!(
        "return document.querySelector({:?}) !== null",
        format!("#content {shows}")
    );
    h.browser.wait_js(&script, tab).await;
}

async fn open_sample(h: &Harness) {
    h.open_viewer("").await;
    h.browser.click("#try-sample").await;
    h.browser
        .wait_js(
            r#"return !document.querySelector('#tabs button[data-tab="pdf"]').disabled"#,
            "the sample",
        )
        .await;
}

#[tokio::test]
async fn the_pdf_download_link_saves_a_non_empty_pdf() {
    let Some(h) = Harness::start("download-pdf", |site| site).await else {
        return;
    };
    open_sample(&h).await;
    open_sample_tab(&h, "pdf", "object.pdf").await;
    let pdf = h
        .browser
        .download(r#"#content a[download="sample.pdf"]"#, "sample.pdf")
        .await;
    assert!(
        pdf.starts_with(b"%PDF-") && pdf.len() > 1000,
        "{} bytes",
        pdf.len()
    );
    assert!(pdf.windows(5).any(|w| w == b"%%EOF"), "a complete PDF");
    h.finish().await;
}

#[tokio::test]
async fn the_text_and_markdown_links_save_the_documents_text() {
    let Some(h) = Harness::start("download-text", |site| site).await else {
        return;
    };
    open_sample(&h).await;
    open_sample_tab(&h, "text", "pre.text").await;
    let text = h
        .browser
        .download(r#"#content a[download="sample.txt"]"#, "sample.txt")
        .await;
    assert!(String::from_utf8(text)
        .unwrap()
        .starts_with("A sample ClarisWorks document\n"));
    open_sample_tab(&h, "markdown", "article.md-preview").await;
    let markdown = h
        .browser
        .download(r#"#content a[download="sample.md"]"#, "sample.md")
        .await;
    assert!(String::from_utf8(markdown)
        .unwrap()
        .contains("A sample ClarisWorks document"));
    h.finish().await;
}
