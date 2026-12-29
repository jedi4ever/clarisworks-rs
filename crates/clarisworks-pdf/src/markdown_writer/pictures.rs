//! Pictures, painting bitmaps and EPS programs in the Markdown.
//!
//! A picture is numbered like `cwk images` numbers it (`picture N`: the N-th embedded
//! picture; the saved preview is never shown) and written once: at its inline token when a
//! text shows it, between the body paragraphs around it (`placement`), else after the text,
//! as [`MediaMode`] says: a link to the file `cwk images` writes, a `data:` URI, or a placeholder
//! `\[picture N\]` when there is no file. Pictures are never shrunk (only the viewer's
//! on-screen rendering does that): files and `data:` URIs hold the stored JPEG bytes or a
//! PNG of every decoded pixel ([`HtmlImages::Original`]).

use super::escape::escape_text;
use crate::build::decode_picture;
use crate::html_writer::image::{data_uri, png_data_uri, HtmlImages};
use crate::model::{Rect, RgbaImage};
use clarisworks::{Document, ObjectKind, PictureKind};
use std::collections::HashSet;

/// How deep nested groups are followed (cycles in corrupt files end here too).
const MAX_DEPTH: usize = 8;

/// File names (relative links) for the media, by position in the document's lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaLinks {
    /// One entry per `Document::pictures` item (`None`: no file, e.g. the preview).
    pub pictures: Vec<Option<String>>,
    /// One per `Document::bitmaps` item.
    pub bitmaps: Vec<Option<String>>,
    /// One per `Document::postscript` item.
    pub postscript: Vec<Option<String>>,
}

/// How pictures are written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum MediaMode {
    /// `\[picture N\]` placeholders (no files).
    #[default]
    Placeholders,
    /// `![picture N](file)` links to files written next to the Markdown.
    Links(MediaLinks),
    /// `![picture N](data:...)`: PNG or JPEG inside the Markdown.
    Embed,
}

/// Indexes (into `Document::pictures`) of the pictures graphics zone `zone_id` shows.
#[must_use]
pub fn inline_pictures(doc: &Document, zone_id: u16) -> Vec<usize> {
    let mut found = Vec::new();
    collect(doc, zone_id, 0, &mut found);
    found
}

fn collect(doc: &Document, zone_id: u16, depth: usize, found: &mut Vec<usize>) {
    let Some(zone) = doc.graphics.iter().find(|z| z.zone_id == zone_id) else {
        return;
    };
    for object in &zone.objects {
        match object.kind {
            ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
                let index = doc.pictures.iter().position(|p| Some(p.offset) == data_offset);
                found.extend(index.filter(|i| !found.contains(i)));
            }
            ObjectKind::Group { zone_id: inner } if depth < MAX_DEPTH => {
                collect(doc, inner, depth + 1, found);
            }
            _ => {}
        }
    }
}

/// Writes media once each and remembers what could not be shown.
pub struct Media<'a> {
    doc: &'a Document,
    mode: &'a MediaMode,
    shown: HashSet<usize>,
    pub warnings: Vec<String>,
}

impl<'a> Media<'a> {
    #[must_use]
    pub fn new(doc: &'a Document, mode: &'a MediaMode) -> Self {
        Media {
            doc,
            mode,
            shown: HashSet::new(),
            warnings: Vec::new(),
        }
    }

    /// The Markdown for picture `index`, the first time it is asked for.
    pub fn picture(&mut self, index: usize) -> Option<String> {
        let picture = self.doc.pictures.get(index)?;
        if picture.kind == PictureKind::Preview || !self.shown.insert(index) {
            return None;
        }
        let number = self.doc.pictures[..=index]
            .iter()
            .filter(|p| p.kind == PictureKind::Embedded)
            .count();
        let label = format!("picture {number}");
        Some(match self.mode {
            MediaMode::Placeholders => placeholder(&label),
            MediaMode::Links(links) => link_or_placeholder(&label, links.pictures.get(index), true),
            MediaMode::Embed => {
                if let Some(uri) = decode_picture(picture)
                    .as_ref()
                    .and_then(|image| data_uri(image, Rect::default(), HtmlImages::Original))
                {
                    image(&label, &uri)
                } else {
                    self.warnings
                        .push(format!("{label} could not be decoded; shown as a placeholder"));
                    placeholder(&label)
                }
            }
        })
    }

    /// Every picture not shown yet, then the bitmaps and EPS programs.
    pub fn remaining(&mut self) -> Vec<String> {
        let mut out: Vec<String> = (0..self.doc.pictures.len())
            .filter_map(|i| self.picture(i))
            .collect();
        for (index, bitmap) in self.doc.bitmaps.iter().enumerate() {
            let label = format!("bitmap {}", index + 1);
            out.push(match self.mode {
                MediaMode::Placeholders => placeholder(&label),
                MediaMode::Links(links) => link_or_placeholder(&label, links.bitmaps.get(index), true),
                MediaMode::Embed => {
                    let rgba = RgbaImage {
                        width: bitmap.width,
                        height: bitmap.height,
                        pixels: bitmap.to_rgba(),
                        jpeg: None,
                        pdf: None,
                    };
                    png_data_uri(&rgba).map_or_else(|| placeholder(&label), |uri| image(&label, &uri))
                }
            });
        }
        for index in 0..self.doc.postscript.len() {
            let label = format!("EPS {}", index + 1);
            out.push(match self.mode {
                MediaMode::Links(links) => link_or_placeholder(&label, links.postscript.get(index), false),
                _ => placeholder(&label),
            });
        }
        out
    }
}

fn placeholder(label: &str) -> String {
    escape_text(&format!("[{label}]"))
}

fn image(label: &str, destination: &str) -> String {
    format!("![{label}]({destination})")
}

/// `![label](file)` (or a plain link for files browsers do not show), else a placeholder.
fn link_or_placeholder(label: &str, file: Option<&Option<String>>, is_image: bool) -> String {
    let Some(Some(file)) = file else {
        return placeholder(label);
    };
    let destination = link_destination(file);
    let extension = std::path::Path::new(file).extension().and_then(|e| e.to_str());
    let shown = extension.is_some_and(|e| !e.eq_ignore_ascii_case("pct") && !e.eq_ignore_ascii_case("bin"));
    if is_image && shown {
        image(label, &destination)
    } else {
        format!("[{label}]({destination})")
    }
}

/// A link destination: `%` written `%25` (browsers decode it), then as is when plain, else
/// in `<…>` with `<`, `>` and `\` escaped.
#[must_use]
pub fn link_destination(file: &str) -> String {
    let file = file.replace('%', "%25");
    let plain = !file.is_empty()
        && file
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./~%+".contains(c));
    if plain {
        return file;
    }
    let mut out = String::from("<");
    for c in file.chars() {
        if matches!(c, '<' | '>' | '\\') {
            out.push('\\');
        }
        out.push(if c == '\n' || c == '\r' { ' ' } else { c });
    }
    out.push('>');
    out
}

#[cfg(test)]
#[path = "pictures_test.rs"]
mod tests;
