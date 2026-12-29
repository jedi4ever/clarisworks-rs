//! Request parameters to paths under the served root, and never outside it.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The real path of `relative` under `root`, or `None` unless it is a regular file inside it.
///
/// `root` must be canonical. Empty, `.` and `..` segments, absolute paths, backslashes, NUL
/// and control characters are refused, and so is a path whose real location (symlinks
/// resolved) is not under `root`.
#[must_use]
pub fn resolve_inside(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.is_empty() || relative.contains('\\') || relative.chars().any(char::is_control) {
        return None;
    }
    if relative.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return None;
    }
    let candidate = std::fs::canonicalize(root.join(relative)).ok()?;
    if !candidate.starts_with(root) || !candidate.is_file() {
        return None;
    }
    Some(candidate)
}

/// The query string as name/value pairs (first value of a name wins). Pairs whose name or
/// value is not valid percent-encoded UTF-8 are dropped.
#[must_use]
pub fn query_params(query: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if let (Some(name), Some(value)) = (percent_decode(name), percent_decode(value)) {
            params.entry(name).or_insert(value);
        }
    }
    params
}

/// Decodes `+` and `%XX` (form encoding); `None` for a bad escape or invalid UTF-8.
#[must_use]
pub fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = bytes.get(index + 1..index + 3)?;
                let hex = std::str::from_utf8(hex).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                index += 2;
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8(out).ok()
}

/// Percent-encodes everything but unreserved characters (RFC 3986).
#[must_use]
pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
#[path = "paths_test.rs"]
mod tests;
