//! HTML building blocks: escaping, links, the script-free page frame, cut-off text, problem
//! blocks.

use super::convert::StepOutput;
use super::paths::percent_encode;
use super::style::STYLE;
use std::fmt::Write;

/// `text` escaped for HTML content and quoted attributes.
#[must_use]
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            c => out.push(c),
        }
    }
    out
}

/// An escaped URL for an attribute; parameters with empty values are left out.
#[must_use]
pub fn href(path: &str, params: &[(&str, &str)]) -> String {
    let query: Vec<String> = params
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name}={}", percent_encode(value)))
        .collect();
    if query.is_empty() {
        esc(path)
    } else {
        esc(&format!("{path}?{}", query.join("&")))
    }
}

/// A complete HTML page without any script (the viewer pages use [`super::viewer_frame`]).
#[must_use]
pub fn page(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{} - cwk serve</title><style>{STYLE}</style></head><body class=\"plain\">{body}</body></html>",
        esc(title)
    )
}

/// `text` as a `<pre>` block, cut at `limit` bytes (on a character boundary).
#[must_use]
pub fn preformatted(text: &str, limit: usize) -> String {
    let mut end = limit.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = format!("<pre>{}</pre>", esc(&text[..end]));
    if end < text.len() {
        let _ = write!(out, "<p class=\"meta\">Cut at {end} of {} bytes.</p>", text.len());
    }
    out
}

/// The step's problems (like a command's stderr), or nothing.
#[must_use]
pub fn problems(label: &str, output: &StepOutput) -> String {
    if output.problems.is_empty() {
        return String::new();
    }
    let status = if output.failed { "failed" } else { "warnings" };
    format!(
        "<pre class=\"error\">{}: {status}\n{}</pre>",
        esc(label),
        esc(&output.problems.join("\n"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_quotes() {
        assert_eq!(
            esc("<script>alert('x') & \"y\"</script>"),
            "&lt;script&gt;alert(&#x27;x&#x27;) &amp; &quot;y&quot;&lt;/script&gt;"
        );
    }

    #[test]
    fn links_encode_then_escape() {
        let link = href("/file", &[("p", "a&b/<c>.cwk"), ("q", ""), ("tab", "info")]);
        assert_eq!(link, "/file?p=a%26b%2F%3Cc%3E.cwk&amp;tab=info");
        assert!(!link.contains('<') && !link.contains('"'));
    }

    #[test]
    fn page_titles_are_escaped() {
        let html = page("<b>x</b>", "");
        assert!(html.contains("<title>&lt;b&gt;x&lt;/b&gt; - cwk serve</title>"));
    }

    #[test]
    fn long_text_is_cut_on_a_char_boundary() {
        let html = preformatted("\u{e9}\u{e9}<", 3);
        assert!(html.starts_with("<pre>\u{e9}</pre>"), "{html}");
        assert!(html.contains("Cut at 2 of 5 bytes"));
    }

    #[test]
    fn problems_are_escaped() {
        let output = StepOutput::failure("<img src=x>");
        assert!(problems("pdf", &output).contains("&lt;img src=x&gt;"));
        assert_eq!(problems("pdf", &StepOutput::default()), "");
    }
}
