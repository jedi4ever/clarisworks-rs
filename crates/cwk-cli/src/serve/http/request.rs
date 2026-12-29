//! Reading one request head: request line and headers, at most [`MAX_REQUEST_BYTES`].

use std::io::Read;

/// Largest request head accepted (request line plus headers), in bytes.
pub const MAX_REQUEST_BYTES: usize = 8 * 1024;

/// The methods `cwk serve` answers; everything else gets 405.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
}

/// A parsed request: method, path (before `?`) and raw query (after `?`, without it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query: String,
}

/// Why a request was refused before any route saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    /// The head is not HTTP/1.x or not valid UTF-8 / ASCII.
    Malformed,
    /// The head is longer than [`MAX_REQUEST_BYTES`].
    TooLarge,
    /// A method other than GET or HEAD.
    MethodNotAllowed,
    /// The client closed the connection or timed out before sending a full head.
    Incomplete,
}

/// Reads and parses one request head from `input`. The body, if any, is never read.
///
/// # Errors
///
/// See [`RequestError`].
pub fn read_request(input: &mut impl Read) -> Result<Request, RequestError> {
    let head = read_head(input)?;
    parse_head(&head)
}

fn read_head(input: &mut impl Read) -> Result<Vec<u8>, RequestError> {
    let mut head = Vec::with_capacity(1024);
    let mut buffer = [0u8; 1024];
    loop {
        let read = input.read(&mut buffer).map_err(|_| RequestError::Incomplete)?;
        if read == 0 {
            return Err(RequestError::Incomplete);
        }
        let searched_from = head.len().saturating_sub(3);
        head.extend_from_slice(&buffer[..read]);
        if let Some(end) = find_end(&head[searched_from..]) {
            head.truncate(searched_from + end);
            if head.len() > MAX_REQUEST_BYTES {
                return Err(RequestError::TooLarge);
            }
            return Ok(head);
        }
        if head.len() > MAX_REQUEST_BYTES {
            return Err(RequestError::TooLarge);
        }
    }
}

/// Offset of the blank line that ends the head (`\r\n\r\n` or a bare `\n\n`).
fn find_end(bytes: &[u8]) -> Option<usize> {
    let crlf = bytes.windows(4).position(|w| w == b"\r\n\r\n");
    let lf = bytes.windows(2).position(|w| w == b"\n\n");
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn parse_head(head: &[u8]) -> Result<Request, RequestError> {
    let text = std::str::from_utf8(head).map_err(|_| RequestError::Malformed)?;
    let line = text.lines().next().ok_or(RequestError::Malformed)?;
    let mut parts = line.split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(RequestError::Malformed);
    };
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || !target.starts_with('/') {
        return Err(RequestError::Malformed);
    }
    if target.bytes().any(|b| b <= b' ' || b >= 0x7f) {
        return Err(RequestError::Malformed);
    }
    let method = match method {
        "GET" => Method::Get,
        "HEAD" => Method::Head,
        other if !other.is_empty() && other.bytes().all(|b| b.is_ascii_uppercase()) => {
            return Err(RequestError::MethodNotAllowed)
        }
        _ => return Err(RequestError::Malformed),
    };
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    Ok(Request {
        method,
        path: path.to_string(),
        query: query.to_string(),
    })
}
