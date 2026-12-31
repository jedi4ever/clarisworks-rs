//! Headers and footers per page from the body's sections (libmwaw
//! `ClarisWksText::updatePageSpanList`): a section runs from its stored first page up to the
//! next section that does not keep the header and footer (`continuous_header_footer`); a
//! section with a title page prints its first page without either; otherwise its pages show
//! the section's header and footer zones (`TextSection::header_footer`: header, left-page
//! header, footer, left-page footer; a left-page zone is used on even pages when set). A
//! section without zones, or a zone id that names no header or footer frame, keeps the
//! document's own (`running_frames`).

use crate::model::Rect;
use clarisworks::{Document, DocumentKind, FramePosition, TextFrame, TextSection};

/// The header and footer frames of one page.
pub type Running<'a> = (Option<&'a TextFrame>, Option<&'a TextFrame>);

/// Per page (`count` pages), the header and footer frames; every page gets `default` when
/// the body has no section that names its own.
#[must_use]
pub fn running_by_page<'a>(doc: &'a Document, default: Running<'a>, count: usize) -> Vec<Running<'a>> {
    let mut pages = vec![default; count];
    let Some(body) = doc
        .text_frames
        .iter()
        .find(|f| f.zone_id == 1 && f.position == FramePosition::Main)
    else {
        return pages;
    };
    let sections = &body.sections;
    if !sections
        .iter()
        .any(|s| s.has_title_page || s.header_footer != [0; 4])
    {
        return pages;
    }
    let frame = |zone: u16, position: FramePosition, fallback: Option<&'a TextFrame>| {
        if zone == 0 {
            return None;
        }
        doc.text_frames
            .iter()
            .find(|f| f.zone_id == zone && f.position == position)
            .or(fallback)
    };
    let mut page = 0;
    let mut index = 0;
    while index < sections.len() && page < count {
        let section = &sections[index];
        index += 1;
        while sections.get(index).is_some_and(|s| s.continuous_header_footer) {
            index += 1;
        }
        let last = sections
            .get(index)
            .map_or(count, |next| first_page(next).clamp(page, count));
        if section.has_title_page && page < last {
            pages[page] = (None, None);
            page += 1;
        }
        for (number, slot) in pages.iter_mut().enumerate().take(last).skip(page) {
            if section.header_footer == [0; 4] {
                continue; // no zones of its own: the document's header and footer
            }
            let left = number % 2 == 1; // 0-based odd index: an even (left) page
            let [header, left_header, footer, left_footer] = section.header_footer;
            let pick = |main: u16, left_zone: u16| if left && left_zone != 0 { left_zone } else { main };
            *slot = (
                frame(pick(header, left_header), FramePosition::Header, default.0),
                frame(pick(footer, left_footer), FramePosition::Footer, default.1),
            );
        }
        page = page.max(last);
    }
    pages
}

/// The box a word-processing or spreadsheet header or footer frame prints in: as tall as the
/// frame's stored page box, at the top (header) or bottom (footer) of the text area inside
/// the margins, as AppleWorks prints them (public `Homework To Do List`: a 72-point header
/// from y 72, its 36-point title on baseline 100; a 15-point footer ending at the bottom
/// margin, baseline 716; spreadsheet `Event Budget`: an 80-point header from y 72, the cells
/// below it). `fallback` when the frame stored no box, or in other kinds.
#[must_use]
pub fn running_rect(doc: &Document, frame: &TextFrame, header: bool, content: Rect, fallback: Rect) -> Rect {
    let stored = stored_height(doc, frame);
    match stored {
        Some(height) if header => Rect {
            y: content.y,
            height,
            ..content
        },
        Some(height) => Rect {
            y: content.bottom() - height,
            height,
            ..content
        },
        None => fallback,
    }
}

/// The stored height of a header or footer frame in a word-processing or spreadsheet
/// document (`None` in other kinds, or when the frame stored no box).
#[must_use]
pub fn stored_height(doc: &Document, frame: &TextFrame) -> Option<f32> {
    let kind = doc.header.kind;
    let stored = frame.stored_columns.first().map(|c| f32::from(c.height));
    stored.filter(|h| *h > 0.0 && matches!(kind, DocumentKind::WordProcessing | DocumentKind::Spreadsheet))
}

fn first_page(section: &TextSection) -> usize {
    usize::try_from(section.first_page).unwrap_or(0)
}
