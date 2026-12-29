//! The pictures tab's files: what `cwk images --bitmaps` writes, in memory and at full
//! resolution, from [`clarisworks_render::picture_files`] (names match the CLI's).

use super::NamedFile;
use clarisworks::Document;

/// Every picture, the preview, every bitmap and every EPS program, in that order.
pub fn picture_files(doc: &Document, stem: &str) -> Vec<NamedFile> {
    let files = clarisworks_render::picture_files(doc, stem);
    (files.into_iter())
        .map(|file| NamedFile {
            name: file.name,
            mime: file.mime,
            note: file.note,
            bytes: file.bytes,
        })
        .collect()
}
