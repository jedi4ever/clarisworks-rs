//! The parsed document: header plus every text frame found in the file.

use crate::bitmap::find_bitmaps;
use crate::byte_reader::ByteReader;
use crate::picture::find_pictures;
use crate::postscript::find_postscript;
use crate::text_frame::parse_text_frame;
use crate::{
    parse_header, plain_text, Bitmap, Encoding, FramePosition, Header, ParseError, Picture, PostScript,
    TextFrame,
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
    Ok(Document {
        header,
        text_frames,
        pictures,
        bitmaps: find_bitmaps(&reader, header.generation),
        postscript: find_postscript(&reader, bytes),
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

    /// The body text, or every frame joined in file order when there is no body.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        match self.main_text_frame() {
            Some(main) => plain_text::render(&main.text, encoding),
            None => self
                .text_frames
                .iter()
                .map(|frame| plain_text::render(&frame.text, encoding))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}
