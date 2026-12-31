//! What tokens (`TextFrame.tokens`) show in the rendered text.
//!
//! The rules follow the plain-text output (`docs/format/text-tokens.md`): a footnote anchor
//! shows `[n]`, numbered in citation order, when its footnote frame exists; a merge field
//! shows `«name»`. Page numbers and the page count need the page: headers and footers are
//! laid out once per page and show them; text that flows lays them out as placeholders
//! ([`deferred_field`], `crate::run_field`) filled once the page is known; the reading order
//! for other writers (Markdown) drops them, as the plain text does.

use crate::run_field::{placeholder, RunField};
use clarisworks::{Document, Encoding, FramePosition, TextFrame, TokenKind};

/// The page a header or footer is laid out for (1-based) and the number of pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageNumbers {
    /// The page being laid out, 1-based.
    pub page: usize,
    /// The number of pages.
    pub count: usize,
}

/// The text the token at byte `offset` of `frame` stands for; `None` without a token or
/// when the token shows nothing here.
#[must_use]
pub fn token_string(
    doc: &Document,
    frame: &TextFrame,
    offset: usize,
    encoding: Encoding,
    pages: Option<PageNumbers>,
) -> Option<String> {
    let token = frame.tokens.iter().find(|t| t.position as usize == offset)?;
    match &token.kind {
        TokenKind::Footnote { zone_id } => {
            footnote_number(doc, frame, offset, *zone_id).map(|n| format!("[{n}]"))
        }
        TokenKind::Field { name } => Some(format!("\u{ab}{}\u{bb}", encoding.decode(name))),
        TokenKind::PageNumber => {
            pages.map(|p| (p.page.saturating_sub(1) + first_page_number(doc)).to_string())
        }
        TokenKind::PageCount => pages.map(|p| p.count.to_string()),
        TokenKind::SectionNumber => pages.map(|_| section_number(frame, offset).to_string()),
        TokenKind::Graphic { .. } | TokenKind::SectionPageNumber | TokenKind::Unknown(_) => None,
    }
}

/// The number the document's first page prints (Format > Document, "Start at page"; 1 when
/// not stored).
#[must_use]
pub fn first_page_number(doc: &Document) -> usize {
    doc.page
        .as_ref()
        .and_then(|p| p.first_page_number)
        .map_or(1, usize::from)
}

/// In text that flows over pages: the text and field the token at `offset` is laid out
/// with. Page fields get a placeholder as wide as the stored page count's digits; footnote
/// marks `[n]` carry their note number. `None` for other tokens ([`token_string`] decides).
#[must_use]
pub fn deferred_field(
    doc: &Document,
    frame: &TextFrame,
    offset: usize,
) -> Option<(String, Option<RunField>)> {
    let token = frame.tokens.iter().find(|t| t.position as usize == offset)?;
    let digits = || placeholder(stored_page_count(doc));
    match &token.kind {
        TokenKind::Footnote { zone_id } => footnote_number(doc, frame, offset, *zone_id)
            .map(|number| (format!("[{number}]"), Some(RunField::NoteAnchor { number }))),
        TokenKind::PageNumber => Some((digits(), Some(RunField::PageNumber))),
        TokenKind::PageCount => Some((digits(), Some(RunField::PageCount))),
        TokenKind::SectionPageNumber => {
            let first_page = section_at(frame, offset).map_or(0, |s| s.first_page);
            Some((digits(), Some(RunField::SectionPage { first_page })))
        }
        TokenKind::SectionNumber => Some((section_number(frame, offset).to_string(), None)),
        _ => None,
    }
}

/// The page count AppleWorks stored (pages across times down), 0 when unknown.
fn stored_page_count(doc: &Document) -> usize {
    doc.page.as_ref().map_or(0, |page| {
        usize::from(page.pages_across.unwrap_or(1)) * usize::from(page.pages_down.unwrap_or(0))
    })
}

/// The section holding byte `offset`: the last one starting at or before it.
fn section_at(frame: &TextFrame, offset: usize) -> Option<&clarisworks::TextSection> {
    frame
        .sections
        .iter()
        .take_while(|s| s.position as usize <= offset)
        .last()
}

/// The 1-based number of the section holding byte `offset` (1 without sections).
fn section_number(frame: &TextFrame, offset: usize) -> usize {
    frame
        .sections
        .iter()
        .filter(|s| s.position as usize <= offset)
        .count()
        .max(1)
}

/// Whether `doc` has a footnote frame with this zone id.
fn has_note(doc: &Document, zone_id: u16) -> bool {
    doc.text_frames
        .iter()
        .any(|f| f.zone_id == zone_id && f.position == FramePosition::Footnote)
}

/// The number of the footnote anchored at `offset`: anchors up to it that have a note.
fn footnote_number(doc: &Document, frame: &TextFrame, offset: usize, zone_id: u16) -> Option<usize> {
    if !has_note(doc, zone_id) {
        return None;
    }
    Some(
        frame
            .tokens
            .iter()
            .filter(|t| t.position as usize <= offset)
            .filter(|t| matches!(t.kind, TokenKind::Footnote { zone_id } if has_note(doc, zone_id)))
            .count(),
    )
}

/// The mark number of the footnote frame `zone_id`, from the anchors in the body frame.
#[must_use]
pub fn note_number(doc: &Document, zone_id: u16) -> Option<usize> {
    let body = doc.main_text_frame()?;
    let anchor = body
        .tokens
        .iter()
        .find(|t| t.kind == TokenKind::Footnote { zone_id })?;
    footnote_number(doc, body, anchor.position as usize, zone_id)
}
