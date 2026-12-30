//! Which files the app opens: the extensions and Mac type codes it registers, and the paths
//! it is started with (Linux and Windows file associations run `cwk-desktop FILE...`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// File name extensions registered for the viewer (`tauri.conf.json`, `Info.plist`).
pub const DOCUMENT_EXTENSIONS: [&str; 3] = ["cwk", "cws", "cwd"];
/// Classic Mac OS type codes registered on macOS (`Info.plist`): word processing, database,
/// spreadsheet, drawing, painting.
pub const MAC_TYPE_CODES: [&str; 5] = ["CWWP", "CWDB", "CWSS", "CWGR", "CWPT"];
/// ClarisWorks's creator code; its files also carry it at bytes 4 to 7.
pub const CREATOR: &str = "BOBO";

/// Whether `path` ends in `.cwk`, `.cws` or `.cwd` (any case), as the web viewer checks.
#[must_use]
pub fn has_document_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| DOCUMENT_EXTENSIONS.iter().any(|d| d.eq_ignore_ascii_case(e)))
}

/// Whether the first bytes of a file hold the `BOBO` signature at offset 4.
#[must_use]
pub fn has_bobo_signature(head: &[u8]) -> bool {
    head.get(4..8) == Some(CREATOR.as_bytes())
}

/// The files among the command-line arguments (without the program name): options such as
/// macOS's `-psn_0_123` are skipped, `file://` URLs become paths. Whether each one is a
/// readable file is checked when it is opened.
#[must_use]
pub fn paths_from_args<I: IntoIterator<Item = OsString>>(args: I) -> Vec<PathBuf> {
    args.into_iter()
        .filter_map(|arg| {
            let text = arg.to_string_lossy();
            if text.starts_with('-') || text.is_empty() {
                None
            } else if text.starts_with("file://") {
                tauri::Url::parse(&text).ok()?.to_file_path().ok()
            } else {
                Some(PathBuf::from(arg))
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "file_type_test.rs"]
mod tests;
