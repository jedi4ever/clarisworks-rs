//! The info pane's facts beyond the summary (ADR 0060): what needs the encoding or the
//! layout. Page count, the product that saved the file, the fonts its font table names,
//! word and character counts of the text, charts, movies and slides.

use super::OpenedDocument;
use clarisworks::{mac_font_name, Document, Encoding, Generation, ObjectKind};
use serde_json::json;

impl OpenedDocument {
    /// The facts as a JSON object: `pages`, `version`, `fonts` (names, in table order,
    /// without repeats), `words`, `characters` (of the plain text, without line breaks),
    /// `charts`, `movies`, `slides` and `masters` (presentations, else `null`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name or the layout's message.
    pub fn document_info(&self, encoding: &str) -> Result<String, String> {
        let pages = self.page_count(encoding)?;
        let chosen = self.encoding(encoding)?;
        let text = self.doc.plain_text(chosen);
        let presentation = self.doc.presentation.as_ref();
        let objects = || self.doc.graphics.iter().flat_map(|zone| &zone.objects);
        let charts = objects()
            .filter(|o| matches!(o.kind, ObjectKind::Chart(_)))
            .count();
        let movies = (objects())
            .filter(|o| matches!(o.kind, ObjectKind::Movie | ObjectKind::QuickTime { .. }))
            .count();
        let facts = json!({
            "pages": pages,
            "version": version(self.doc.header.generation, self.doc.header.generation_byte),
            "fonts": font_names(&self.doc),
            "words": text.split_whitespace().count(),
            "characters": text.chars().filter(|c| *c != '\n' && *c != '\r').count(),
            "charts": charts,
            "movies": movies,
            "slides": presentation.map(|p| p.slides.len()),
            "masters": presentation.map(|p| p.masters.len()),
        });
        Ok(facts.to_string())
    }
}

/// The product that saved the file, as people name it (the header's version byte tells
/// ClarisWorks 2 from 3; version 5 files are ClarisWorks 5 and AppleWorks 5 alike).
fn version(generation: Generation, byte: u8) -> &'static str {
    match generation {
        Generation::ClarisWorks1 => "ClarisWorks 1",
        Generation::ClarisWorks2To3 if byte == 2 => "ClarisWorks 2",
        Generation::ClarisWorks2To3 => "ClarisWorks 3",
        Generation::ClarisWorks4 => "ClarisWorks 4",
        Generation::ClarisWorks5 => "ClarisWorks 5 or AppleWorks 5",
        Generation::AppleWorks6 => "AppleWorks 6",
    }
}

/// The font table's names (Mac Roman; the classic font number's name when blank), once each.
fn font_names(doc: &Document) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for font in &doc.fonts {
        let stored = Encoding::MacRoman.decode(&font.name);
        let name = match stored.trim() {
            "" => mac_font_name(font.id)
                .map(|n| Encoding::MacRoman.decode(n))
                .unwrap_or_default(),
            trimmed => trimmed.to_string(),
        };
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}
