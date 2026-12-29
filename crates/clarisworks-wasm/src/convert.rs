//! The conversions behind the bindings, kept free of wasm types so they
//! can be tested natively. Every one parses under `Limits::default()`: the
//! bytes come from users' files.

use clarisworks::{parse_with, Document, EncodingChoice, Limits};

/// Parses `bytes` under `limits` (file size, frames, pictures, objects).
fn parse_untrusted(bytes: &[u8], limits: &Limits) -> Result<Document, String> {
    parse_with(bytes, limits).map_err(|e| e.to_string())
}

fn parse(bytes: &[u8]) -> Result<Document, String> {
    parse_untrusted(bytes, &Limits::default())
}

pub fn to_json(bytes: &[u8]) -> Result<String, String> {
    let doc = parse(bytes)?;
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}

pub fn to_plain_text(bytes: &[u8], encoding: &str) -> Result<String, String> {
    let choice = EncodingChoice::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    let doc = parse(bytes)?;
    Ok(doc.plain_text(choice.resolve(&doc)))
}

#[cfg(feature = "pdf")]
/// The document rendered to PDF bytes (layout and fonts as `cwk pdf`).
pub fn to_pdf(bytes: &[u8], encoding: &str) -> Result<Vec<u8>, String> {
    let choice = EncodingChoice::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    let doc = parse(bytes)?;
    clarisworks_render::render_pdf(&doc, choice.resolve(&doc)).map_err(|e| e.to_string())
}

#[cfg(feature = "pdf")]
/// The document rendered as one self-contained HTML page (layout as `cwk html`).
pub fn to_html(bytes: &[u8], encoding: &str) -> Result<String, String> {
    let choice = EncodingChoice::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    let doc = parse(bytes)?;
    clarisworks_render::render_html(&doc, choice.resolve(&doc)).map_err(|e| e.to_string())
}

#[cfg(feature = "pdf")]
/// The document as Markdown (as `cwk md` without picture files).
pub fn to_markdown(bytes: &[u8], encoding: &str) -> Result<String, String> {
    let choice = EncodingChoice::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    let doc = parse(bytes)?;
    Ok(clarisworks_render::render_markdown(&doc, choice.resolve(&doc)))
}

#[cfg(feature = "pdf")]
/// One SVG document per page of the drawing layout (as `cwk svg`).
pub fn to_svg(bytes: &[u8], encoding: &str) -> Result<Vec<String>, String> {
    let choice = EncodingChoice::from_name(encoding).ok_or(format!("unknown encoding '{encoding}'"))?;
    let doc = parse(bytes)?;
    Ok(clarisworks_render::render_svg(&doc, choice.resolve(&doc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_header() -> Vec<u8> {
        let mut bytes = vec![0u8; 300];
        bytes[0] = 6;
        bytes[4..8].copy_from_slice(b"BOBO");
        bytes[278] = 1;
        bytes
    }

    #[test]
    fn converts_a_header_only_file() {
        let json = to_json(&minimal_header()).unwrap();
        assert!(json.contains("\"AppleWorks6\""), "{json}");
        assert_eq!(to_plain_text(&minimal_header(), "mac-roman").unwrap(), "");
        assert_eq!(to_plain_text(&minimal_header(), "auto").unwrap(), "");
    }

    #[test]
    fn reports_errors_as_text() {
        assert!(to_json(b"not a cwk file").unwrap_err().contains("BOBO"));
        assert!(to_plain_text(&minimal_header(), "ebcdic").is_err());
    }

    #[test]
    fn parses_under_the_safety_limits() {
        let mut tiny = Limits::default();
        tiny.max_file_bytes = 100;
        assert!(parse_untrusted(&minimal_header(), &tiny).is_err());
        assert!(parse_untrusted(&minimal_header(), &Limits::default()).is_ok());
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn renders_a_header_only_file_as_one_empty_page() {
        let pdf = to_pdf(&minimal_header(), "auto").unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(to_pdf(b"not a cwk file", "mac-roman").is_err());
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn renders_a_header_only_file_as_one_empty_html_page() {
        let html = to_html(&minimal_header(), "auto").unwrap();
        assert_eq!(html.matches("class=\"page\"").count(), 1);
        assert!(to_html(b"not a cwk file", "mac-roman").is_err());
        assert!(to_html(&minimal_header(), "ebcdic").is_err());
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn draws_a_header_only_file_as_one_svg_page_under_the_limits() {
        let pages = to_svg(&minimal_header(), "auto").unwrap();
        assert_eq!(pages.len(), 1);
        assert!(pages[0].starts_with("<svg "), "{}", pages[0]);
        assert!(to_svg(b"not a cwk file", "mac-roman").is_err());
        assert!(to_svg(&minimal_header(), "ebcdic").is_err());
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn writes_a_header_only_file_as_empty_markdown() {
        assert_eq!(to_markdown(&minimal_header(), "auto").unwrap(), "");
        assert!(to_markdown(b"not a cwk file", "mac-roman").is_err());
        assert!(to_markdown(&minimal_header(), "ebcdic").is_err());
    }
}
