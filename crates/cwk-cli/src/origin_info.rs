//! The `cwk info` lines on who made the file: the saving and creating versions, the
//! platform and the PRONOM id (`docs/format/header.md`, "Creating version and platform").

use clarisworks::{product_name, Document, Generation, Platform};
use std::fmt::Write;

/// `saved by:`, `created by:` and `pronom:` lines.
pub fn origin_lines(doc: &Document) -> String {
    let origin = &doc.origin;
    let mut out = format!("saved by: {}\n", version(origin.saved_version));
    let old = !matches!(
        doc.header.generation,
        Generation::ClarisWorks5 | Generation::AppleWorks6
    );
    let created = match (origin.created_version, old) {
        (_, true) => "not stored (generation 1-4 file)".to_string(),
        (None, false) => "unknown".to_string(),
        (Some(bytes), false) => version(bytes),
    };
    let platform = match origin.platform {
        Some(Platform::Windows) => ", Windows",
        Some(Platform::Mac) => ", Mac",
        _ => "",
    };
    let _ = writeln!(out, "created by: {created}{platform}");
    let _ = writeln!(out, "pronom: {}", doc.header.pronom_id().unwrap_or("none"));
    out
}

/// A product name and the four version bytes, e.g. `AppleWorks 6 (version bytes 06 07 e1 00)`.
fn version(bytes: [u8; 4]) -> String {
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{} (version bytes {})",
        product_name(bytes[0]).unwrap_or("unknown"),
        hex.join(" ")
    )
}
