//! `cwk svg`: writes [`clarisworks_render::render_svg`]'s pages as `<stem>-page-<n>.svg`
//! (ADRs 0014, 0037).

use clarisworks::{Document, Encoding};
use std::path::Path;

/// Writes `<stem>-page-<n>.svg` for every page; returns the file names.
pub fn write_pages(
    doc: &Document,
    stem: &str,
    out_dir: &Path,
    encoding: Encoding,
) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let mut names = Vec::new();
    for (number, svg) in (1..).zip(clarisworks_render::render_svg(doc, encoding)) {
        let name = format!("{stem}-page-{number}.svg");
        std::fs::write(out_dir.join(&name), svg).map_err(|e| format!("{name}: {e}"))?;
        names.push(name);
    }
    Ok(names)
}
