//! The font a character run names, for its family, width and line metrics.

use crate::fonts::classic_font_name;
use clarisworks::{CharRun, Document, Encoding, Generation};

/// The run's font name: `Document::font_name` (the font table in v4–6, stored names), or
/// the classic Mac font number in v1–3; `None` when unnamed.
#[must_use]
pub fn run_font_name(doc: &Document, run: &CharRun) -> Option<String> {
    if let Some(name) = doc.font_name(run.font_id) {
        return Some(Encoding::MacRoman.decode(name));
    }
    let classic = matches!(
        doc.header.generation,
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3
    );
    classic
        .then(|| classic_font_name(run.font_id))
        .flatten()
        .map(str::to_owned)
}
