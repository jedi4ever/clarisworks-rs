//! The viewers' info facts as JSON (ADR 0060, ADR 0065): one implementation for the web
//! viewer's `summaryJson()`/`documentInfo()` exports and `cwk serve`'s `/info.json`, so both
//! viewers show the same facts. The page count comes from the caller's layout
//! ([`crate::Converter::pages`], laid out once and kept by both viewers).

use clarisworks::{mac_font_name, Document, Encoding, EncodingChoice, Generation, ObjectKind};
use serde_json::{json, Map, Value};

/// The info tab's summary of `doc` as a JSON object: header (`generation`,
/// `generation_byte`, `kind`), the encoding `auto` picks (`detected_encoding`), how many of
/// each structure (`counts`), the page setup (`page`), the stored Document Info fields
/// (`summary`, empty ones left out) and, for a clip-art library only, `"library": true`.
#[must_use]
pub fn viewer_summary_json(doc: &Document) -> String {
    let encoding = EncodingChoice::Auto.resolve(doc);
    let pictures = doc.pictures.len() + doc.bitmaps.len() + doc.postscript.len();
    let mut summary = Map::new();
    if let Some(fields) = &doc.summary {
        for (name, value) in fields.fields() {
            if !value.is_empty() {
                let text = encoding.decode(value).replace(['\r', '\n'], " ");
                summary.insert(name.into(), Value::String(text));
            }
        }
    }
    let facts = json!({
        "generation": doc.header.generation,
        "generation_byte": doc.header.generation_byte,
        "kind": doc.header.kind,
        "detected_encoding": encoding_name(encoding),
        "counts": {
            "text_frames": doc.text_frames.len(),
            "spreadsheets": doc.spreadsheets.len(),
            "databases": doc.databases.len(),
            "tables": doc.spreadsheets.len() + doc.databases.len(),
            "embedded_pictures": doc.pictures.len(),
            "bitmaps": doc.bitmaps.len(),
            "eps": doc.postscript.len(),
            "pictures": pictures,
            "graphics_zones": doc.graphics.len(),
            "fonts": doc.fonts.len(),
            "rulers": doc.rulers.len(),
            "marks": doc.marks.len(),
        },
        "page": doc.page,
        "summary": summary,
    });
    let mut facts = facts;
    if doc.is_library() {
        facts["library"] = Value::Bool(true);
    }
    facts.to_string()
}

/// The info pane's facts beyond the summary as a JSON object: `pages` (the caller's layout's
/// page count), `version` (the product that saved the file), `fonts` (names in table order,
/// once each), `words` and `characters` (of the plain text in `encoding`, line breaks not
/// counted), `charts`, `movies`, `slides` and `masters` (presentations, else `null`) and
/// `entries` (a clip-art library's, else `null`).
#[must_use]
pub fn viewer_info_json(doc: &Document, encoding: Encoding, pages: usize) -> String {
    let text = doc.plain_text(encoding);
    let presentation = doc.presentation.as_ref();
    let objects = || doc.graphics.iter().flat_map(|zone| &zone.objects);
    let charts = objects()
        .filter(|o| matches!(o.kind, ObjectKind::Chart(_)))
        .count();
    let movies = (objects())
        .filter(|o| matches!(o.kind, ObjectKind::Movie | ObjectKind::QuickTime { .. }))
        .count();
    let facts = json!({
        "pages": pages,
        "version": version(doc.header.generation, doc.header.generation_byte),
        "fonts": font_names(doc),
        "words": text.split_whitespace().count(),
        "characters": text.chars().filter(|c| *c != '\n' && *c != '\r').count(),
        "charts": charts,
        "movies": movies,
        "slides": presentation.map(|p| p.slides.len()),
        "masters": presentation.map(|p| p.masters.len()),
        "entries": doc.library.as_ref().map(|l| l.entries.len()),
    });
    facts.to_string()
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

/// The name the encoding selector uses for `encoding`.
fn encoding_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::MacRoman => "mac-roman",
        Encoding::Windows1252 => "windows-1252",
        Encoding::ShiftJis => "shift-jis",
    }
}
