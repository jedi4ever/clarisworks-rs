//! A clip-art library as Markdown (ADR 0073): a gallery. A line saying how many entries
//! the library holds, then per entry in palette order a `## name` heading, the entry's
//! picture as [`MediaMode`] says (a link to its SVG file, an SVG `data:` URI, or the
//! placeholder `\[entry N\]`) and the text of its text boxes.

use super::escape::{escape_heading, escape_line_start, escape_text};
use super::front_matter::front_matter;
use super::media_text::{image, link_or_placeholder, placeholder};
use super::{MarkdownDocument, MarkdownOptions, MediaMode};
use crate::html_writer::image::base64;
use clarisworks::{Document, Encoding};

/// The gallery, or `None` for a document.
#[must_use]
pub fn library_markdown(
    doc: &Document,
    encoding: Encoding,
    options: &MarkdownOptions,
) -> Option<MarkdownDocument> {
    let library = doc.library.as_ref()?;
    let mut blocks: Vec<String> = options
        .front_matter
        .iter()
        .map(|info| front_matter(doc, info, encoding))
        .collect();
    let count = library.entries.len();
    blocks.push(format!(
        "Clip-art library, {count} {}.",
        if count == 1 { "entry" } else { "entries" }
    ));
    for (index, entry) in library.entries.iter().enumerate() {
        let name = entry.name_text(encoding);
        let label = format!("entry {}", index + 1);
        let title = if name.trim().is_empty() {
            label.clone()
        } else {
            name.trim().to_string()
        };
        let alt = escape_text(&title);
        blocks.push(format!("## {}", escape_heading(&title)));
        blocks.push(match &options.media {
            MediaMode::Placeholders => placeholder(&label),
            MediaMode::Links(links) => match links.entries.get(index) {
                Some(Some(_)) => link_or_placeholder(&alt, links.entries.get(index), true),
                _ => placeholder(&label),
            },
            // Entry SVGs only fail when the bundled fonts do (never in a release build).
            MediaMode::Embed => {
                crate::library_entry_svg(doc, index, encoding).map_or(placeholder(&label), |svg| {
                    image(
                        &alt,
                        &format!("data:image/svg+xml;base64,{}", base64(svg.as_bytes())),
                    )
                })
            }
        });
        let own = doc.library_entry_text(index, encoding);
        let body: Vec<String> = own
            .lines()
            .map(|line| escape_line_start(&escape_text(line)))
            .collect();
        if !body.is_empty() {
            blocks.push(body.join("  \n"));
        }
    }
    let mut text = blocks.join("\n\n");
    text.push('\n');
    Some(MarkdownDocument {
        text,
        warnings: Vec::new(),
    })
}
