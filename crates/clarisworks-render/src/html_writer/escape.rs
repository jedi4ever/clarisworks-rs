//! Escaping for HTML text and attributes, and number formatting for CSS and SVG.
//!
//! Document text is untrusted: every character that could open markup or leave an
//! attribute is replaced by an entity, and control characters (which have no place in HTML
//! and could confuse parsers) are dropped.

/// `text` safe for element content and double- or single-quoted attribute values.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Lengths are clamped to this many points either way (a page is at most a few thousand).
const MAX_LENGTH: f64 = 100_000.0;

/// A length for CSS or SVG: at most two decimals, no exponent, clamped to
/// `±MAX_LENGTH`; `0` for NaN and infinity.
#[must_use]
pub fn num(value: f32) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let clamped = f64::from(value).clamp(-MAX_LENGTH, MAX_LENGTH);
    let rounded = (clamped * 100.0).round() / 100.0;
    let text = format!("{rounded:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" || text.is_empty() {
        "0".into()
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_quotes() {
        assert_eq!(
            escape("<script>alert('x')</script> & \"q\""),
            "&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt; &amp; &quot;q&quot;"
        );
    }

    #[test]
    fn drops_control_characters_and_keeps_unicode() {
        assert_eq!(escape("a\u{0}b\u{1b}c\u{7f}\td\u{85}é—日"), "abc dé—日");
    }

    #[test]
    fn formats_numbers_short_and_finite() {
        assert_eq!(num(72.0), "72");
        assert_eq!(num(12.345), "12.35");
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(-0.001), "0");
        assert_eq!(num(-3.1), "-3.1");
        assert_eq!(num(f32::NAN), "0");
        assert_eq!(num(f32::INFINITY), "0");
        assert_eq!(num(1e30), "100000");
        assert_eq!(num(-1e30), "-100000");
    }
}
