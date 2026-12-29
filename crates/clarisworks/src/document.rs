//! The parsed document: header plus every text frame found in the file.

use crate::byte_reader::ByteReader;
use crate::graphics::find_graphics_zones;
use crate::layout::{layout_pages, parse_page_setup, text_reading_order, PageLayout, PageSetup, TextPiece};
use crate::picture::find_pictures;
use crate::text_frame::parse_text_frame;
use crate::{
    parse_header, plain_text, DocumentKind, Encoding, FramePosition, GraphicsZone, Header, ParseError,
    Picture, TextFrame,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Document {
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Graphics zones (drawing layer, master pages, groups) in file order.
    pub graphics: Vec<GraphicsZone>,
    /// Paper and margins from the document header record, if it validates.
    pub page_setup: Option<PageSetup>,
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
        .collect::<Vec<_>>();
    let graphics = find_graphics_zones(&reader, header.generation, &text_frames);
    let pictures = find_pictures(&reader, bytes.len());
    Ok(Document {
        header,
        text_frames,
        pictures,
        graphics,
        page_setup: parse_page_setup(bytes, header.generation),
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

    /// Word processing and drawings: every text frame in reading order
    /// (headers and footers, page-placed frames, the body, then the rest;
    /// ADR 0014). Other kinds: the body text, or every frame in file order.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        let pieces: Vec<String> = match (self.header.kind, self.main_text_frame()) {
            (DocumentKind::WordProcessing | DocumentKind::Drawing, _) => text_reading_order(self)
                .into_iter()
                .filter_map(|piece| match piece {
                    TextPiece::Literal(text) => Some(text),
                    TextPiece::Zone { zone_id, range } => {
                        let frame = self.text_frames.iter().find(|frame| frame.zone_id == zone_id)?;
                        Some(plain_text::render(frame.text.get(range)?, encoding))
                    }
                })
                .collect(),
            (_, Some(main)) => vec![plain_text::render(&main.text, encoding)],
            (_, None) => self
                .text_frames
                .iter()
                .map(|f| plain_text::render(&f.text, encoding))
                .collect(),
        };
        pieces
            .into_iter()
            .filter(|piece| !piece.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Every page with its placed objects (shapes, pictures, text frames,
    /// groups flattened) in absolute page coordinates, back to front.
    #[must_use]
    pub fn layout(&self) -> Vec<PageLayout> {
        layout_pages(self)
    }
}
