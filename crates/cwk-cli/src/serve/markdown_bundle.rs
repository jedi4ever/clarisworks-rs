//! The Markdown with its pictures (ADR 0028): the markdown tab's preview and the `.zip`
//! download. Pictures are linked as `pictures/<file>` and kept at full resolution (the
//! files `cwk md --images` writes).

use super::convert::{content_type, Asset, StepOutput};
use super::zip::zip_stored;
use crate::md_export::markdown_media;
use clarisworks::{Document, Encoding};
use clarisworks_render::markdown_writer::{render_markdown_with, MarkdownOptions, MediaMode};

/// Folder of the pictures, relative to the Markdown file.
pub const PICTURE_FOLDER: &str = "pictures/";

/// The Markdown linking `pictures/<file>`, with those files as assets.
///
/// # Errors
///
/// A bitmap that cannot be encoded as PNG.
pub fn markdown_bundle(doc: &Document, stem: &str, encoding: Encoding) -> Result<StepOutput, String> {
    let (links, files) = markdown_media(doc, &archive_name(stem), PICTURE_FOLDER)?;
    let options = MarkdownOptions {
        media: MediaMode::Links(links),
        ..MarkdownOptions::default()
    };
    let markdown = render_markdown_with(doc, encoding, &options);
    let assets = files
        .into_iter()
        .map(|file| Asset {
            content_type: content_type(&file.file_name),
            name: file.file_name,
            note: file.note,
            bytes: file.bytes,
        })
        .collect();
    Ok(StepOutput {
        text: markdown.text,
        assets,
        problems: markdown
            .warnings
            .into_iter()
            .map(|w| format!("warning: {w}"))
            .collect(),
        failed: false,
    })
}

/// A file name safe inside the archive: no folder separators, never empty or `..`.
fn archive_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned.chars().all(|c| c == '.') {
        "document".into()
    } else {
        cleaned
    }
}

/// `<stem>.md` and the `pictures/` folder as one ZIP archive; `None` past the ZIP limits.
#[must_use]
pub fn markdown_zip(output: &StepOutput, stem: &str) -> Option<Vec<u8>> {
    let mut files: Vec<(String, &[u8])> =
        vec![(format!("{}.md", archive_name(stem)), output.text.as_bytes())];
    for asset in &output.assets {
        files.push((
            format!("{PICTURE_FOLDER}{}", archive_name(&asset.name)),
            &asset.bytes,
        ));
    }
    zip_stored(&files)
}
