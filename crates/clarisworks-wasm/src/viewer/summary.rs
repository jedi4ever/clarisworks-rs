//! The info tab's facts (what `cwk info` prints, as JSON for the page to lay out): header,
//! the encoding `auto` picks, how many of each structure, page setup and document summary.

use clarisworks::{Document, Encoding, EncodingChoice};
use serde_json::{json, Map, Value};

/// The facts of `doc` as a JSON object.
#[must_use]
pub fn summary_json(doc: &Document) -> String {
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
    facts.to_string()
}

/// The name the encoding selector uses for `encoding`.
fn encoding_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::MacRoman => "mac-roman",
        Encoding::Windows1252 => "windows-1252",
        Encoding::ShiftJis => "shift-jis",
    }
}
