//! Word processing as a flowing Word document: the body paragraphs in reading order with
//! their rulers and styles, sections with their columns, the header and footer with page
//! fields, footnotes, pictures in the flow, and the page-placed frames, pictures and shapes
//! anchored at their page positions to a paragraph on their page (`flow_anchors`).

use super::flow_anchors::{anchor_pages, merge_pieces, Piece as FlowPiece};
use super::main_chain::{chained_main, in_frames, squeezed, zone_rects};
use super::page_items::{behind_tables, placed_objects, Placed};
use super::running::{place_running, running_frames};
use super::runs::RunConverter;
use super::{geometry, page_spec};
use crate::docx::model::{Block, DocxDocument, Para, Piece, Section};
use clarisworks::{Document, DocumentKind, Encoding};
use clarisworks_render::internals::build::{
    frame_paragraphs_for_layout, hooks, page_notes, reading_order_for_pages, FlowBlock,
};
use clarisworks_render::internals::layout::TextMeasure;
use clarisworks_render::model::Rect;
use clarisworks_render::style::Paragraph;
use std::collections::HashMap;

/// Whether `doc` is word processing whose body flows (not laid out in frames).
#[must_use]
pub fn flows(doc: &Document) -> bool {
    doc.header.kind == DocumentKind::WordProcessing
        && doc.presentation.is_none()
        && (!hooks::body_frames(doc).is_empty() || chained_main(doc).is_some())
}

/// The flowing document of `doc`.
#[must_use]
pub fn flow_document(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> DocxDocument {
    let geometry = geometry(doc);
    let notes = page_notes(doc, encoding);
    let converter = RunConverter {
        measure,
        notes: notes
            .iter()
            .enumerate()
            .map(|(index, (number, _))| (*number, index + 1))
            .collect(),
    };
    let footnotes = notes
        .iter()
        .map(|(_, paragraphs)| {
            paragraphs
                .iter()
                .map(|p| converter.paragraph(p))
                .map(without_mark)
                .collect()
        })
        .collect();
    let mut pieces = Vec::new();
    let mut trailing: Vec<Para> = Vec::new();
    let (blocks, main_rects, body_text) = body_blocks(doc, encoding);
    for block in blocks {
        match block {
            FlowBlock::Paragraph(paragraph) => pieces.push(FlowPiece::new(paragraph)),
            FlowBlock::Media(media) => {
                let picture = media.image.as_ref().and_then(|image| {
                    let scale = (geometry.content.width / media.width.max(1.0)).min(1.0);
                    super::raster::picture_of(image, media.width * scale, media.height * scale)
                });
                let runs = picture.map(Piece::Picture).into_iter().collect();
                pieces.push(FlowPiece::new(Paragraph::default()).with_para(Para {
                    runs,
                    ..Para::default()
                }));
            }
            FlowBlock::Notes(notes) => {
                trailing.extend(notes.iter().flatten().map(|p| converter.paragraph(p)));
            }
        }
    }
    let mut by_page = page_objects(doc, encoding, measure, &main_rects, &body_text);
    anchor_pages(&mut pieces, &mut by_page, measure, geometry.content);
    let mut section = Section {
        page: page_spec(&geometry),
        new_page: true,
        ..Section::default()
    };
    let pages = pieces.iter().map(|p| p.page + 1).max().unwrap_or(1);
    let frames = running_frames(doc, pages);
    let running = |frame: Option<&clarisworks::TextFrame>| -> Vec<Para> {
        frame.map_or_else(Vec::new, |frame| {
            frame_paragraphs_for_layout(doc, frame, encoding)
                .iter()
                .map(|p| converter.paragraph(p))
                .collect()
        })
    };
    section.header = running(frames.header);
    section.footer = running(frames.footer);
    section.title_page = frames.title_page;
    if chained_main(doc).is_some() {
        place_running(doc, &frames, &geometry, &mut section.page);
    }
    let mut sections = Vec::new();
    for (index, (paragraph, mut para, blocks)) in merge_pieces(pieces, &converter).into_iter().enumerate() {
        if let Some(start) = &paragraph.section {
            if index == 0 {
                section.columns.clone_from(&start.columns);
            } else {
                let next = Section {
                    page: section.page,
                    columns: start.columns.clone(),
                    new_page: start.new_page,
                    ..Section::default()
                };
                sections.push(std::mem::replace(&mut section, next));
                para.page_break_before = false;
            }
        }
        section.blocks.extend(blocks);
        section.blocks.push(Block::Paragraph(para));
    }
    section.blocks.extend(trailing.into_iter().map(Block::Paragraph));
    sections.push(section);
    DocxDocument {
        sections,
        footnotes,
        ..DocxDocument::default()
    }
}

/// The page-placed objects by page, without the body's own text blocks (`main_chain`), the
/// objects painted before a page's floating table behind the text (`behind_tables`).
fn page_objects(
    doc: &Document,
    encoding: Encoding,
    measure: &dyn TextMeasure,
    main_rects: &[(usize, Rect)],
    body_text: &str,
) -> HashMap<usize, Vec<Placed>> {
    let placed = hooks::placed_items(doc, encoding, &geometry(doc), measure);
    let mut by_page: HashMap<usize, Vec<Placed>> = HashMap::new();
    for item in placed
        .into_iter()
        .filter(|item| !in_frames(item, main_rects, body_text))
    {
        by_page
            .entry(item.page)
            .or_default()
            .extend(placed_objects(std::slice::from_ref(&item.item)));
    }
    for placed in by_page.values_mut() {
        behind_tables(placed);
    }
    by_page
}

/// The blocks in reading order, with a chained body (`main_chain`) in front; its frames and
/// its text without white space, to leave its text blocks out of the placed objects.
fn body_blocks(doc: &Document, encoding: Encoding) -> (Vec<FlowBlock>, Vec<(usize, Rect)>, String) {
    let mut blocks = reading_order_for_pages(doc, encoding).blocks;
    let Some(main) = chained_main(doc) else {
        return (blocks, Vec::new(), String::new());
    };
    let body = frame_paragraphs_for_layout(doc, main, encoding);
    let text = squeezed(&body);
    blocks.splice(0..0, body.into_iter().map(FlowBlock::Paragraph));
    (blocks, zone_rects(doc, main.zone_id), text)
}

/// A note's first paragraph without the `[n] ` mark the renderer puts in front (Word draws
/// its own reference mark).
fn without_mark(mut para: Para) -> Para {
    let drop_first = match para.runs.first_mut() {
        Some(Piece::NoteRef(..)) => true,
        Some(Piece::Text(text, _)) => {
            if let Some((number, rest)) = text.strip_prefix('[').and_then(|t| t.split_once("] ")) {
                if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
                    *text = rest.to_string();
                }
            }
            text.is_empty()
        }
        _ => false,
    };
    if drop_first {
        para.runs.remove(0);
    }
    para
}

#[cfg(test)]
#[path = "flow_test.rs"]
mod tests;
