//! Where a text frame sits in the document, from the high nibble of the
//! DSET text-type byte (libmwaw `ClarisWksText::readDSETZone`).

use serde::Serialize;

/// Where a text frame sits in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FramePosition {
    /// The document body (zone 1).
    Main,
    /// The page header.
    Header,
    /// The page footer.
    Footer,
    /// A footnote's text.
    Footnote,
    /// A free-standing text frame (text box) placed on a page.
    Frame,
    /// Text inside a table cell.
    Table,
    /// A nibble value with no known meaning.
    Unknown(u8),
}

impl FramePosition {
    /// The position for a DSET text-type byte and the zone id it belongs to.
    #[must_use]
    pub fn from_text_type(text_type: u8, zone_id: u16) -> FramePosition {
        match text_type >> 4 {
            0 if zone_id == 1 => FramePosition::Main,
            2 => FramePosition::Header,
            4 => FramePosition::Footer,
            6 => FramePosition::Footnote,
            8 => FramePosition::Frame,
            0xe => FramePosition::Table,
            other => FramePosition::Unknown(other),
        }
    }
}
