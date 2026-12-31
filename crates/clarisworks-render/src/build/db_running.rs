//! The document's own header and footer on a printed database page (ADR 0068). AppleWorks
//! prints the header at the top of the text area and the footer at its bottom, each as tall
//! as its text, and the layout's parts between them: public `Dark Side` (a one-line
//! Helvetica-Bold 12 header at the 20-point top margin, baseline 29) starts its first record
//! below it and fits 49 records a page, not 50; `Sales Report` and `Names and Addresses`
//! end their footers at the bottom margin (baseline 753). A frame that stored its box
//! (generation 5) keeps that height; older files store none, so the laid-out text gives it.

use super::db_items::printed_layout;
use super::db_pages::layout_area;
use super::hooks::PageGeometry;
use super::page_setup::running_frames;
use super::text_runs::frame_paragraphs_on_page;
use super::PageNumbers;
use crate::layout::{break_paragraph, BrokenLine, TextMeasure};
use crate::model::Rect;
use clarisworks::{Document, Encoding, TextFrame};

/// For a database printed in a layout, the boxes its header and footer print in (zero high
/// when it has none); `None` for other documents.
#[must_use]
pub fn database_running_rects(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Option<(Rect, Rect)> {
    printed_layout(doc)?;
    let area = layout_area(doc, page.content);
    let (header, footer) = running_frames(doc);
    let height = |frame: Option<&TextFrame>| {
        frame.map_or(0.0, |frame| {
            frame_height(doc, frame, encoding, area.width, measure)
        })
    };
    let (top, bottom) = (height(header), height(footer));
    if top + bottom >= area.height {
        return None;
    }
    let header = Rect { height: top, ..area };
    let footer = Rect {
        y: area.bottom() - bottom,
        height: bottom,
        ..area
    };
    Some((header, footer))
}

/// `area` less the header's and footer's boxes: where the layout's parts print.
#[must_use]
pub fn records_area(area: Rect, running: Option<(Rect, Rect)>) -> Rect {
    match running {
        Some((header, footer)) => Rect {
            y: area.y + header.height,
            height: area.height - header.height - footer.height,
            ..area
        },
        None => area,
    }
}

/// The frame's stored height, else the height of its text laid out `width` wide.
fn frame_height(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    width: f32,
    measure: &dyn TextMeasure,
) -> f32 {
    if let Some(stored) = frame.stored_columns.first().map(|c| f32::from(c.height)) {
        if stored > 0.0 {
            return stored;
        }
    }
    let numbers = PageNumbers { page: 1, count: 1 };
    let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
    let mut height = 0.0;
    for (index, paragraph) in paragraphs.iter().enumerate() {
        if index > 0 {
            height += paragraph.format.space_before;
        }
        let lines = break_paragraph(paragraph, width, measure);
        height += lines.iter().map(BrokenLine::height).sum::<f32>() + paragraph.format.space_after;
    }
    height
}
