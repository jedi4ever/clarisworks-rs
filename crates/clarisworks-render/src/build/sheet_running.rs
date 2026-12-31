//! The part of a printed spreadsheet page its cells may use: the text area less the header
//! and footer, which print inside it (`section_running::running_rect`). Emulator prints of
//! the public stationery: `Event Budget`'s cells start right below its 80-point header (page
//! clip from y 72 + 80), `Writing Styles Matrix` and `Event Schedule` one point below theirs.

use super::page_setup::running_frames;
use super::section_running::stored_height;
use crate::model::Rect;
use clarisworks::Document;

/// `content` less the stored heights of the document's header (top) and footer (bottom).
#[must_use]
pub fn cell_area(doc: &Document, content: Rect) -> Rect {
    let (header, footer) = running_frames(doc);
    let height =
        |frame: Option<&clarisworks::TextFrame>| frame.and_then(|f| stored_height(doc, f)).unwrap_or(0.0);
    let (top, bottom) = (height(header), height(footer));
    if top + bottom >= content.height {
        return content;
    }
    Rect {
        y: content.y + top,
        height: content.height - top - bottom,
        ..content
    }
}
