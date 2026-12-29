//! The parsed document: header plus every text frame found in the file.

use crate::plain_text::Renderer;
use crate::{
    parse_with, Bitmap, Encoding, FramePosition, Header, LimitedParseError, Limits, ParseError, Picture,
    PostScript, TextFrame, ZoneSummary,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Painting bitmaps (bitmap `DSET` zones) in file order.
    pub bitmaps: Vec<Bitmap>,
    /// Embedded EPS programs in file order.
    pub postscript: Vec<PostScript>,
    /// Every non-text zone, in file order (used to place inline graphics).
    pub zones: Vec<ZoneSummary>,
}

/// Parses a whole file. Unknown or damaged zones are skipped, never guessed.
///
/// # Errors
///
/// Fails only when the header is unusable (see [`parse_header`]).
pub fn parse(bytes: &[u8]) -> Result<Document, ParseError> {
    match parse_with(bytes, &Limits::unlimited()) {
        Ok(doc) => Ok(doc),
        Err(LimitedParseError::Parse(err)) => Err(err),
        Err(LimitedParseError::Limit(_)) => unreachable!("unlimited parsing passed a limit"),
    }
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
