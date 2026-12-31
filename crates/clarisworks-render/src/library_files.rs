//! A clip-art library's entries as files (ADR 0073): each entry as an SVG document of just
//! what it covers, drawn by the same layout and SVG writer as the contact sheet. Pictures
//! and paintings inside an entry are in its SVG at full resolution; `cwk images` and
//! [`crate::picture_files`] also keep them as their own files.

use crate::svg_writer::write_svg_view;
use crate::{build_pages_with_options, OutputFile, RenderOptions};
use clarisworks::{Document, Encoding};

/// Library entry `index` as an SVG document the size of the entry (its art and nothing
/// else, no name); `None` for a document, an index past the last entry, or when the
/// bundled fonts fail.
#[must_use]
pub fn library_entry_svg(doc: &Document, index: usize, encoding: Encoding) -> Option<String> {
    let mut one = doc.library_entry(index)?;
    // No name under the art: the sheet leaves unnamed entries unlabelled.
    if let Some(library) = one.library.as_mut() {
        library.entries[0].name.clear();
    }
    // Combinators, not `?`: past `library_entry` none of these can be missing.
    let frame = one.library_sheet().and_then(|sheet| {
        sheet
            .first()
            .and_then(|page| page.cells.first())
            .map(|cell| cell.frame)
    });
    let page = build_pages_with_options(&one, encoding, &RenderOptions::default())
        .ok()
        .and_then(|pages| pages.into_iter().next());
    frame.zip(page).map(|(frame, page)| {
        let view = crate::model::Rect {
            x: frame.left,
            y: frame.top,
            width: frame.width().max(1.0),
            height: frame.height().max(1.0),
        };
        write_svg_view(&page, view)
    })
}

/// Every entry of a clip-art library as `<stem>-entry-<n>.svg` (numbered from 1, palette
/// order); empty for a document.
#[must_use]
pub fn library_entry_files(doc: &Document, stem: &str, encoding: Encoding) -> Vec<OutputFile> {
    let Some(library) = &doc.library else {
        return Vec::new();
    };
    (library.entries.iter().enumerate())
        .filter_map(|(index, entry)| library_entry_svg(doc, index, encoding).map(|svg| (index, entry, svg)))
        .map(|(index, entry, svg)| {
            let note = format!(
                "\"{}\", {}, {} x {} pt",
                entry.name_text(encoding),
                entry.kind.name(),
                entry.bounds.width(),
                entry.bounds.height()
            );
            OutputFile {
                name: format!("{stem}-entry-{}.svg", index + 1),
                mime: "image/svg+xml",
                note,
                bytes: svg.into_bytes(),
            }
        })
        .collect()
}
