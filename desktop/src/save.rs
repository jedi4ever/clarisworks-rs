//! Save As: the page offers bytes and a suggested file name; the user picks the path in the
//! native save panel and only that path is written. Nothing here lets the page name a folder.

use std::path::Path;

/// Names longer than this (in characters) are cut; file systems allow about 255 bytes.
const MAX_NAME_CHARS: usize = 120;

/// What the save panel's file type list offers for each extension the viewer writes.
const KINDS: [(&str, &str); 12] = [
    ("pdf", "PDF document"),
    ("html", "HTML page"),
    ("md", "Markdown"),
    ("txt", "Plain text"),
    ("json", "JSON"),
    ("csv", "CSV table"),
    ("png", "PNG picture"),
    ("jpg", "JPEG picture"),
    ("eps", "EPS picture"),
    ("pct", "PICT picture"),
    ("pdf", "PDF picture"),
    ("bin", "Raw data"),
];

/// The suggested name made safe to show as the panel's default: no folders, no characters
/// Windows or macOS refuse, no leading dots or trailing dots and spaces, at most
/// `MAX_NAME_CHARS` characters (the extension kept); `document` when nothing is left.
#[must_use]
pub fn safe_file_name(suggested: &str) -> String {
    let base = suggested.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned
        .trim_start_matches(['.', ' '])
        .trim_end_matches(['.', ' ']);
    let name = shorten(trimmed);
    if name.is_empty() {
        "document".to_owned()
    } else {
        name
    }
}

fn shorten(name: &str) -> String {
    if name.chars().count() <= MAX_NAME_CHARS {
        return name.to_owned();
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if ext.len() <= 8 => (stem, format!(".{ext}")),
        _ => (name, String::new()),
    };
    let keep = MAX_NAME_CHARS.saturating_sub(ext.chars().count());
    format!("{}{ext}", stem.chars().take(keep).collect::<String>())
}

/// The panel's file type filter for `name`: label and extension, when the viewer writes it.
#[must_use]
pub fn filter_for(name: &str) -> Option<(&'static str, &'static str)> {
    let ext = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    KINDS
        .iter()
        .find(|(e, _)| *e == ext)
        .map(|(e, label)| (*label, *e))
}

/// Decodes the page's `encodeURIComponent` name (an IPC header is ASCII). Invalid escapes or
/// UTF-8 give `None`.
#[must_use]
pub fn decode_component(encoded: &str) -> Option<String> {
    let bytes = encoded.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Writes `bytes` to the path the user chose. Refuses a folder (the panel never returns one,
/// but the check is cheap).
///
/// # Errors
/// The path is a folder, or the I/O error.
pub fn write_chosen(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.is_dir() {
        return Err(format!("{} is a folder", path.display()));
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
#[path = "save_test.rs"]
mod tests;
