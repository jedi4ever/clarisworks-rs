//! What a [`Document`] that is a clip-art library answers: its entries' objects, the
//! contact sheet renderers draw, and the text listing (`cwk text`).

use super::Library;
use crate::layout::{entry_objects, library_sheet, LibrarySheetPage, TextPiece};
use crate::plain_text::render_pieces;
use crate::{Document, Encoding, ObjectKind, PlacedObject};

impl Document {
    /// True for a ClarisWorks 5 clip-art library ([`Document::library`] holds its entries).
    #[must_use]
    pub fn is_library(&self) -> bool {
        self.library.is_some()
    }

    /// Library entry `index`'s object and everything in it (nested groups flattened), back
    /// to front, moved so the entry's top-left corner is at the origin; empty for a document
    /// or an index past the last entry.
    #[must_use]
    pub fn library_entry_objects(&self, index: usize) -> Vec<PlacedObject> {
        entry_objects(self, index, (0.0, 0.0))
    }

    /// The contact sheet renderers draw for a library ([`Document::layout`] places the entries'
    /// objects in these cells): pages of entries at their own size, each with a cell for its
    /// name. `None` for a document.
    #[must_use]
    pub fn library_sheet(&self) -> Option<Vec<LibrarySheetPage>> {
        library_sheet(self)
    }

    /// A copy of this library holding only entry `index` (with everything the file holds, so
    /// the entry's zones and pictures resolve): convert it to get one entry on its own.
    /// `None` for a document or an index past the last entry.
    #[must_use]
    pub fn library_entry(&self, index: usize) -> Option<Document> {
        let library = self.library.as_ref()?;
        let entries = vec![library.entries.get(index)?.clone()];
        let mut one = self.clone();
        one.library = Some(Library {
            entries,
            ..library.clone()
        });
        Some(one)
    }
}

/// Each entry's name on a line, then the text of its text boxes; entries apart by an empty line.
pub fn library_text(doc: &Document, library: &Library, encoding: Encoding) -> String {
    let blocks: Vec<String> = library
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut block = entry.name_text(encoding);
            let text = doc.library_entry_text(index, encoding);
            if !text.is_empty() {
                block.push('\n');
                block.push_str(&text);
            }
            block
        })
        .collect();
    blocks.join("\n\n")
}

impl Document {
    /// The text of library entry `index`'s text boxes, back to front, each box from a new
    /// line, decoded with `encoding`; empty for an entry without text, a document, or an
    /// index past the last entry.
    #[must_use]
    pub fn library_entry_text(&self, index: usize, encoding: Encoding) -> String {
        entry_text(self, index, encoding)
    }
}

fn entry_text(doc: &Document, index: usize, encoding: Encoding) -> String {
    let mut pieces = Vec::new();
    for placed in doc.library_entry_objects(index) {
        let ObjectKind::TextFrame {
            zone_id,
            link_index: 0,
        } = placed.object.kind
        else {
            continue;
        };
        let Some(frame) = doc.text_frames.iter().find(|f| f.zone_id == zone_id) else {
            continue;
        };
        if !pieces.is_empty() {
            pieces.push(TextPiece::Break);
        }
        pieces.push(TextPiece::Zone {
            zone_id,
            range: 0..frame.text.len(),
        });
    }
    render_pieces(doc, &pieces, encoding).trim().to_string()
}
