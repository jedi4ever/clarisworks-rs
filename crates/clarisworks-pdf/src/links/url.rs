//! The URL allow-list: a document's URL becomes a link only when it is an absolute `http`,
//! `https` or `mailto` URL made of plain printable ASCII.

/// Longest URL kept (the v5 mark stores at most a few hundred bytes).
const MAX_URL: usize = 2048;

/// `raw` (trimmed) when it may be written as a link target, else `None`.
///
/// Refused: other schemes (`javascript:`, `data:`, `file:`, `vbscript:` …), relative and
/// scheme-relative URLs, `http(s)` without a host, empty `mailto:`, and any URL holding a
/// space, a control or non-ASCII character, or one of `<>"'\` and the backquote, so the
/// result needs no further escaping to stay one URL in HTML, Markdown or PDF.
#[must_use]
pub fn safe_url(raw: &str) -> Option<String> {
    let url = raw.trim();
    if url.is_empty() || url.len() > MAX_URL {
        return None;
    }
    let plain = url
        .chars()
        .all(|c| c.is_ascii_graphic() && !matches!(c, '<' | '>' | '"' | '\'' | '\\' | '`'));
    if !plain {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    let allowed = if let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    {
        rest.chars().next().is_some_and(|c| !matches!(c, '/' | '?' | '#'))
    } else if let Some(address) = lower.strip_prefix("mailto:") {
        !address.is_empty()
    } else {
        false
    };
    allowed.then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::safe_url;

    #[test]
    fn keeps_http_https_and_mailto() {
        for url in [
            "http://www.claris.com",
            "HTTPS://example.org/a?b=c#d",
            "mailto:someone@example.org",
            " http://example.org/ ",
        ] {
            assert_eq!(safe_url(url).as_deref(), Some(url.trim()));
        }
    }

    #[test]
    fn refuses_other_schemes_relative_urls_and_odd_characters() {
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            " javascript:alert(1)",
            "data:text/html,<b>x</b>",
            "file:///etc/passwd",
            "vbscript:msgbox",
            "//example.org/x",
            "/relative/path",
            "page.html",
            "#top",
            "http://",
            "http:///path",
            "mailto:",
            "http://exa mple.org",
            "http://example.org/\"onmouseover=x",
            "http://example.org/<script>",
            "http://example.org/'x",
            "http://example.org/\\x",
            "http://example.org/`x",
            "http://exämple.org",
            "http://example.org/\u{0}",
            "java\tscript:alert(1)",
            "",
        ] {
            assert_eq!(safe_url(url), None, "{url:?}");
        }
        assert_eq!(safe_url(&format!("http://e.org/{}", "a".repeat(3000))), None);
    }
}
