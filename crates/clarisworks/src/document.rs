//! The parsed document: header plus every text frame found in the file.

use crate::byte_reader::ByteReader;
use crate::picture::find_pictures;
use crate::plain_text::Renderer;
use crate::text_frame::parse_text_frame;
use crate::zone_summary::summarise_zone;
use crate::{parse_header, Encoding, FramePosition, Header, ParseError, Picture, TextFrame, ZoneSummary};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Every non-text zone, in file order (used to place inline graphics).
    pub zones: Vec<ZoneSummary>,
}

/// Parses a whole file. Unknown or damaged zones are skipped, never guessed.
///
/// # Errors
///
/// Fails only when the header is unusable (see [`parse_header`]).
pub fn parse(bytes: &[u8]) -> Result<Document, ParseError> {
    let header = parse_header(bytes)?;
    let reader = ByteReader::new(bytes);
    let text_frames = reader
        .find_tags(*b"DSET")
        .filter_map(|offset| parse_text_frame(&reader, offset, header.generation))
        .collect();
    let pictures = find_pictures(&reader, bytes.len());
    let zones = reader
        .find_tags(*b"DSET")
        .filter_map(|offset| summarise_zone(&reader, offset, header.generation))
        .collect();
    Ok(Document {
        header,
        text_frames,
        pictures,
        zones,
    })
}

impl Document {
    /// The body text frame (zone 1), if the document has one.
    #[must_use]
    pub fn main_text_frame(&self) -> Option<&TextFrame> {
        self.text_frames
            .iter()
            .find(|f| f.position == FramePosition::Main)
    }

    /// The body text with footnotes, merge fields and inline text boxes;
    /// without a body, every frame no token shows, joined in file order.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        Renderer::new(&self.text_frames, &self.zones, encoding).document()
    }
}
