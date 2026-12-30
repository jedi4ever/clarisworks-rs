//! `cwk svg`: writes [`clarisworks_render::render_svg_with`]'s pages (the laid-out pages of
//! `cwk pdf` and `cwk html`) as `<stem>-page-<n>.svg` (ADRs 0037, 0049).

use clarisworks::{Document, Encoding};
use std::path::Path;

/// Writes `<stem>-page-<n>.svg` for every page (with notes pages when `slide_notes`);
/// returns the file names.
pub fn write_pages(
    doc: &Document,
    stem: &str,
    out_dir: &Path,
    encoding: Encoding,
    slide_notes: bool,
) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let options = crate::clock::render_options()?.slide_notes(slide_notes);
    let mut names = Vec::new();
    for (number, svg) in (1..).zip(clarisworks_render::render_svg_with(doc, encoding, &options)) {
        let name = format!("{stem}-page-{number}.svg");
        std::fs::write(out_dir.join(&name), svg).map_err(|e| format!("{name}: {e}"))?;
        names.push(name);
    }
    Ok(names)
}
