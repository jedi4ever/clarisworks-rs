//! The reading-order layer between the parsed model and page layout.
//!
//! A [`FlowDoc`] is the document as a reader meets it: body paragraphs in order, pictures no
//! layout places, then notes, plus warnings about what could not be shown. It knows nothing
//! about pages, so other back ends (HTML, Markdown) can reuse it. Placed frames, tables and
//! headers are not part of the flow: they come from the page-layout hooks.

use super::hooks;
use super::picture_cache::decode_cached;
use super::text_runs::{frame_paragraphs, frame_paragraphs_for_layout};
use super::tokens::note_number;
use crate::model::RgbaImage;
use crate::style::{Paragraph, StyledText};
use clarisworks::{Document, DocumentKind, Encoding, FramePosition, Picture};

/// The document in reading order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowDoc {
    /// The blocks in reading order.
    pub blocks: Vec<FlowBlock>,
    /// What could not be rendered faithfully, for the user (e.g. undecodable pictures).
    pub warnings: Vec<String>,
}

/// One block of the reading order.
#[derive(Debug, Clone, PartialEq)]
pub enum FlowBlock {
    /// A paragraph of styled text.
    Paragraph(Paragraph),
    /// A picture or other media, at its natural size in points.
    Media(MediaBlock),
    /// Footnotes, one paragraph list per note frame (rendered as end notes for now).
    Notes(Vec<Vec<Paragraph>>),
}

/// A picture with its natural size; `image` is `None` when it could not be decoded.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaBlock {
    /// Natural width in points.
    pub width: f32,
    /// Natural height in points.
    pub height: f32,
    /// The decoded pixels, `None` when the picture could not be decoded.
    pub image: Option<RgbaImage>,
}

/// Builds the reading order of `doc`.
#[must_use]
pub fn reading_order(doc: &Document, encoding: Encoding) -> FlowDoc {
    order(doc, encoding, frame_paragraphs, false)
}

/// Like [`reading_order`], for the page layout: page fields are placeholders the pages fill
/// and footnote marks carry their note ([`frame_paragraphs_for_layout`]); the notes of
/// marks go to the page bottom ([`page_notes`]), only notes no mark cites stay at the end.
/// A printed spreadsheet shows its cells and drawn objects only: pictures no object places
/// there are its charts' pictograms, which AppleWorks does not print (public `Lease vs
/// Purchase`, ADR 0070).
#[must_use]
pub fn reading_order_for_pages(doc: &Document, encoding: Encoding) -> FlowDoc {
    let mut flow = order(doc, encoding, frame_paragraphs_for_layout, true);
    if doc.header.kind == DocumentKind::Spreadsheet {
        flow.blocks.retain(|block| !matches!(block, FlowBlock::Media(_)));
    }
    flow
}

/// The notes the body's marks cite, by mark number, each starting with its mark.
#[must_use]
pub fn page_notes(doc: &Document, encoding: Encoding) -> Vec<(usize, Vec<Paragraph>)> {
    notes(doc, encoding, frame_paragraphs_for_layout)
        .into_iter()
        .filter_map(|(number, note)| Some((number?, note)))
        .collect()
}

type Paragraphs = fn(&Document, &clarisworks::TextFrame, Encoding) -> Vec<Paragraph>;

fn order(doc: &Document, encoding: Encoding, frame_paragraphs: Paragraphs, cited_elsewhere: bool) -> FlowDoc {
    let mut flow = FlowDoc::default();
    for frame in hooks::body_frames(doc) {
        // Inline graphics are runs of their paragraph (`build::inline_objects`).
        let paragraphs = frame_paragraphs(doc, frame, encoding);
        flow.blocks
            .extend(paragraphs.into_iter().map(FlowBlock::Paragraph));
    }
    for (index, picture) in doc.pictures.iter().enumerate() {
        if hooks::flows_after_body(doc, picture) {
            let media = media_block(picture);
            if media.image.is_none() {
                flow.warnings.push(format!(
                    "picture {} (offset {}) could not be decoded; drawn as an empty frame",
                    index + 1,
                    picture.offset
                ));
            }
            flow.blocks.push(FlowBlock::Media(media));
        }
    }
    let mut notes = notes(doc, encoding, frame_paragraphs);
    if cited_elsewhere {
        notes.retain(|(number, _)| number.is_none());
    }
    if !notes.is_empty() {
        flow.blocks
            .push(FlowBlock::Notes(notes.into_iter().map(|(_, n)| n).collect()));
    }
    flow
}

/// Every note frame with text and its mark number: cited notes in mark order, then the
/// others in file order.
fn notes(
    doc: &Document,
    encoding: Encoding,
    frame_paragraphs: Paragraphs,
) -> Vec<(Option<usize>, Vec<Paragraph>)> {
    let mut notes: Vec<(Option<usize>, Vec<Paragraph>)> = doc
        .text_frames
        .iter()
        .filter(|frame| frame.position == FramePosition::Footnote)
        .map(|frame| {
            let number = note_number(doc, frame.zone_id);
            (number, numbered(number, frame_paragraphs(doc, frame, encoding)))
        })
        .filter(|(_, paragraphs)| !paragraphs.is_empty())
        .collect();
    // Cited notes in mark order, then the others in file order (the sort is stable).
    notes.sort_by_key(|(number, _)| number.unwrap_or(usize::MAX));
    notes
}

/// Starts a note's first paragraph with its mark `[n] `.
fn numbered(number: Option<usize>, mut paragraphs: Vec<Paragraph>) -> Vec<Paragraph> {
    if let (Some(number), Some(first)) = (number, paragraphs.first_mut()) {
        let style = first.runs.first().map_or(first.empty_style, |run| run.style);
        first
            .runs
            .insert(0, StyledText::plain(format!("[{number}] "), style));
    }
    paragraphs
}

fn media_block(picture: &Picture) -> MediaBlock {
    let side = |v: i32| f32::from(u16::try_from(v).unwrap_or(u16::MAX));
    MediaBlock {
        width: side(picture.width()),
        height: side(picture.height()),
        image: decode_cached(picture),
    }
}
