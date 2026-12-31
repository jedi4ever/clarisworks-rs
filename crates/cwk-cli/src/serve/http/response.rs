//! A response and the security headers every response carries.

use std::fmt::Write as _;
use std::io::Write;

/// Content Security Policy of HTML pages: no scripts, inline styles, own images and frames,
/// own objects (the PDF).
pub const HTML_POLICY: &str = "default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; \
frame-src 'self'; object-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'self'";
/// Content Security Policy of the viewer's own pages (index, file page): the HTML policy plus
/// the static scripts `cwk serve` serves itself (ADR 0022), their requests to this server's
/// read-only data routes and the page thumbnails they show from `blob:` URLs (ADR 0065).
/// Never used for `/html`.
pub const VIEWER_POLICY: &str = "default-src 'none'; script-src 'self'; connect-src 'self'; \
img-src 'self' data: blob:; style-src 'unsafe-inline'; frame-src 'self'; object-src 'self'; form-action 'self'; base-uri 'none'; \
frame-ancestors 'self'";
/// Content Security Policy of everything else.
pub const OTHER_POLICY: &str = "default-src 'none'; frame-ancestors 'self'";

/// One response: status, content type, body and extra headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
    /// Replaces the policy chosen by content type (only [`VIEWER_POLICY`] today).
    pub policy: Option<&'static str>,
}

impl Response {
    /// A response with `body` of `content_type`.
    #[must_use]
    pub fn new(status: u16, content_type: &str, body: Vec<u8>) -> Response {
        Response {
            status,
            content_type: content_type.to_string(),
            body,
            headers: Vec::new(),
            policy: None,
        }
    }

    /// An HTML page.
    #[must_use]
    pub fn html(body: String) -> Response {
        Response::new(200, "text/html; charset=utf-8", body.into_bytes())
    }

    /// A viewer page: HTML that may load `/assets/app.js` ([`VIEWER_POLICY`]).
    #[must_use]
    pub fn viewer(body: String) -> Response {
        Response {
            policy: Some(VIEWER_POLICY),
            ..Response::html(body)
        }
    }

    /// A short plain-text response (errors).
    #[must_use]
    pub fn text(status: u16, text: &str) -> Response {
        Response::new(status, "text/plain; charset=utf-8", text.as_bytes().to_vec())
    }

    /// `status` with its reason phrase as the body.
    #[must_use]
    pub fn status(status: u16) -> Response {
        Response::text(status, &format!("{status} {}\n", reason(status)))
    }

    /// Adds a header.
    #[must_use]
    pub fn with_header(mut self, name: &str, value: &str) -> Response {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    /// Writes status line, headers and (unless `head_only`) the body.
    ///
    /// # Errors
    ///
    /// Any write error of `out`.
    pub fn write_to(&self, out: &mut impl Write, head_only: bool) -> std::io::Result<()> {
        let policy = if let Some(policy) = self.policy {
            policy
        } else if self.content_type.starts_with("text/html") {
            HTML_POLICY
        } else {
            OTHER_POLICY
        };
        let mut head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
Content-Security-Policy: {policy}\r\nX-Content-Type-Options: nosniff\r\n\
X-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\n\
Connection: close\r\n",
            self.status,
            reason(self.status),
            self.content_type,
            self.body.len()
        );
        for (name, value) in &self.headers {
            let _ = write!(head, "{name}: {value}\r\n");
        }
        head.push_str("\r\n");
        out.write_all(head.as_bytes())?;
        if !head_only {
            out.write_all(&self.body)?;
        }
        out.flush()
    }
}

/// The reason phrase of the statuses `cwk serve` sends.
#[must_use]
pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}
