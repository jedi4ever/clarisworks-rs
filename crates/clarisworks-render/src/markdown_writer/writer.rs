//! Puts the parts together: front matter, text frames in reading order (or the document's
//! table), spreadsheet frames, the pictures no text showed, footnote definitions.

use super::front_matter::front_matter;
use super::headings::HeadingGuess;
use super::inline::{render_inlines, InlineContext, NoteNumbers};
use super::links::MarkdownLinks;
use super::notes::definitions;
use super::paragraphs::{frame_paragraphs, MdParagraph};
use super::pictures::Media;
use super::placement::{page_picture_places, render_placed, PicturePlaces};
use super::tables::{frame_tables, main_table, MarkdownTable};
use super::{MarkdownDocument, MarkdownOptions};
use crate::build::hooks::header_footer_frames;
use crate::links::LinkTable;
use clarisworks::{
    body_reading_order, text_reading_order, Document, DocumentKind, Encoding, FramePosition, TextPiece,
};

/// A part of the document before it is written.
enum Part {
    /// Paragraphs of one frame and the page-anchored pictures among them.
    Text(Vec<MdParagraph>, PicturePlaces),
    Table(MarkdownTable),
}

pub fn write(doc: &Document, encoding: Encoding, options: &MarkdownOptions) -> MarkdownDocument {
    if let Some(gallery) = super::library::library_markdown(doc, encoding, options) {
        return gallery;
    }
    let parts = parts(doc, encoding, options);
    let all: Vec<&MdParagraph> = parts
        .iter()
        .flat_map(|part| match part {
            Part::Text(paragraphs, _) => paragraphs.iter().collect(),
            Part::Table(_) => Vec::new(),
        })
        .collect();
    let guess = options.guess_headings.then(|| HeadingGuess::new(&all));
    let note_zones = note_zones(doc, encoding);
    let notes_of = |zone: u16| {
        doc.text_frames
            .iter()
            .find(|f| f.zone_id == zone && f.position == FramePosition::Footnote)
            .map(|f| frame_paragraphs(doc, f, encoding))
            .unwrap_or_default()
    };
    let mut blocks: Vec<String> = options
        .front_matter
        .iter()
        .map(|info| front_matter(doc, info, encoding))
        .collect();
    let mut warnings = Vec::new();
    let mut media = Media::new(doc, &options.media);
    let mut notes = NoteNumbers::default();
    let table = LinkTable::from_document(doc, encoding);
    let links = MarkdownLinks {
        table: &table,
        html_anchors: options.html_inline,
    };
    {
        let mut picture = |index: usize| media.picture(index);
        let mut context = InlineContext {
            html_underline: options.html_inline,
            note_zones: &note_zones,
            notes: &mut notes,
            picture: &mut picture,
            links: Some(links),
        };
        for part in &parts {
            match part {
                Part::Text(paragraphs, places) => {
                    blocks.extend(render_placed(paragraphs, places, guess.as_ref(), &mut context));
                }
                Part::Table(table) => {
                    blocks.push(table.markdown.clone());
                    if let Some(note) = &table.truncated {
                        blocks.push(format!("*{note}*"));
                        warnings.push(note.clone());
                    }
                }
            }
        }
    }
    blocks.extend(media.remaining());
    let mut no_pictures = |_: usize| None;
    let mut context = InlineContext {
        html_underline: options.html_inline,
        note_zones: &note_zones,
        notes: &mut notes,
        picture: &mut no_pictures,
        links: Some(links),
    };
    let definitions = definitions(&mut context, &notes_of);
    let uncited: Vec<u16> = note_zones
        .iter()
        .copied()
        .filter(|z| !context.notes.cited.contains(z))
        .collect();
    for zone in uncited {
        let text: Vec<String> = notes_of(zone)
            .iter()
            .map(|p| render_inlines(&p.inlines, &mut context))
            .filter(|t| !t.is_empty())
            .collect();
        blocks.extend(text);
    }
    blocks.extend(definitions);
    warnings.extend(media.warnings);
    let mut text = blocks.join("\n\n");
    if !text.is_empty() {
        text.push('\n');
    }
    MarkdownDocument { text, warnings }
}

/// Footnote frames that have text.
fn note_zones(doc: &Document, encoding: Encoding) -> Vec<u16> {
    doc.text_frames
        .iter()
        .filter(|f| f.position == FramePosition::Footnote)
        .filter(|f| {
            frame_paragraphs(doc, f, encoding)
                .iter()
                .any(|p| !p.plain().trim().is_empty())
        })
        .map(|f| f.zone_id)
        .collect()
}

fn parts(doc: &Document, encoding: Encoding, options: &MarkdownOptions) -> Vec<Part> {
    let mut parts = Vec::new();
    match doc.header.kind {
        DocumentKind::Spreadsheet | DocumentKind::Database => {
            parts.extend(main_table(doc, encoding).map(Part::Table));
        }
        DocumentKind::Painting => {}
        _ => parts.extend(
            text_parts(doc, encoding, options)
                .into_iter()
                .map(|(paragraphs, places)| Part::Text(paragraphs, places)),
        ),
    }
    parts.extend(frame_tables(doc, encoding).into_iter().map(Part::Table));
    parts
}

/// Paragraphs per text frame in reading order: headers, the rest, footers.
/// The word-processing body also gets its page-anchored pictures placed.
fn text_parts(
    doc: &Document,
    encoding: Encoding,
    options: &MarkdownOptions,
) -> Vec<(Vec<MdParagraph>, PicturePlaces)> {
    if let Some(parts) = super::slides::slide_parts(doc, encoding) {
        return parts;
    }
    let pieces = match doc.header.kind {
        DocumentKind::WordProcessing | DocumentKind::Drawing => text_reading_order(doc),
        _ => body_reading_order(doc),
    };
    let mut zones: Vec<u16> = Vec::new();
    for piece in &pieces {
        if let TextPiece::Zone { zone_id, .. } = piece {
            if !zones.contains(zone_id) {
                zones.push(*zone_id);
            }
        }
    }
    let (header, footer) = header_footer_frames(doc);
    let (header, footer) = (header.map(|f| f.zone_id), footer.map(|f| f.zone_id));
    let (mut headers, mut body, mut footers) = (Vec::new(), Vec::new(), Vec::new());
    for zone in zones {
        let Some(frame) = doc.text_frames.iter().find(|f| f.zone_id == zone) else {
            continue;
        };
        let is_header = frame.position == FramePosition::Header || Some(zone) == header;
        let is_footer = frame.position == FramePosition::Footer || Some(zone) == footer;
        let target = match frame.position {
            FramePosition::Footnote => continue,
            _ if is_header => &mut headers,
            _ if is_footer => &mut footers,
            _ => &mut body,
        };
        let places =
            if frame.position == FramePosition::Main && doc.header.kind == DocumentKind::WordProcessing {
                page_picture_places(doc, frame, encoding)
            } else {
                PicturePlaces::default()
            };
        target.push((frame_paragraphs(doc, frame, encoding), places));
    }
    if !options.headers {
        headers.clear();
        footers.clear();
    }
    headers.into_iter().chain(body).chain(footers).collect()
}
