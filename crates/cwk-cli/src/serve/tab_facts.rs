//! Small facts about a document's tabs and files, computed without rendering anything.

use clarisworks::Document;

/// `tables` and/or `pictures` when the document has none, counted from the model (nothing is
/// rendered): the same lists the tables and pictures tabs turn into files.
#[must_use]
pub fn empty_tabs(doc: &Document) -> String {
    let tables = doc.spreadsheets.len() + doc.databases.len();
    let pictures = doc.pictures.len() + doc.bitmaps.len() + doc.postscript.len();
    let names = [(tables, "tables"), (pictures, "pictures")];
    let empty: Vec<&str> = names
        .iter()
        .filter(|(n, _)| *n == 0)
        .map(|(_, name)| *name)
        .collect();
    empty.join(" ")
}

/// Content type of a picture file by its extension.
#[must_use]
pub fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("png") => "image/png",
        Some("jpg") => "image/jpeg",
        Some("eps") => "application/postscript",
        Some("csv") => "text/csv; charset=utf-8",
        _ => "application/octet-stream",
    }
}
