//! The parsed document: header plus every text frame found in the file.

use crate::byte_reader::ByteReader;
use crate::picture::find_pictures;
use crate::style::{font_encoding_hint, font_name, parse_styles, resolve_rulers};
use crate::text_frame::parse_text_frame;
use crate::{
    parse_header, plain_text, Encoding, FontName, FramePosition, Header, PageSetup, ParagraphRun, ParseError,
    Picture, Ruler, StyleSheet, TextFrame,
};
use serde::Serialize;

/// A parsed document. Not `Eq`: page setup and rulers hold `f32` points.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Document {
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Page size, margins, header/footer zones (`DocHeader`, `DocInfo`, print record).
    pub page: Option<PageSetup>,
    /// Font table: by position in v4–6, by Mac font number in v1–3 (see [`Document::font_name`]).
    pub fonts: Vec<FontName>,
    /// Paragraph formats; [`ParagraphRun::ruler_id`] indexes this list.
    pub rulers: Vec<Ruler>,
    /// Named styles (v4–6).
    pub styles: StyleSheet,
}

/// Parses a whole file. Unknown or damaged zones are skipped, never guessed.
///
/// # Errors
///
/// Fails only when the header is unusable (see [`parse_header`]).
pub fn parse(bytes: &[u8]) -> Result<Document, ParseError> {
    let header = parse_header(bytes)?;
    let reader = ByteReader::new(bytes);
    let mut text_frames: Vec<TextFrame> = reader
        .find_tags(*b"DSET")
        .filter_map(|offset| parse_text_frame(&reader, offset, header.generation))
        .collect();
    let pictures = find_pictures(&reader, bytes.len());
    let styles = parse_styles(&reader, bytes.len(), header.generation);
    resolve_rulers(&mut text_frames, &styles, header.generation);
    Ok(Document {
        header,
        text_frames,
        pictures,
        page: styles.page,
        fonts: styles.fonts,
        rulers: styles.rulers,
        styles: styles.sheet,
    })
}

impl Document {
    /// Name of the font a [`crate::CharRun::font_id`] refers to, for every
    /// generation (v1–3 fall back to the classic Mac font numbers).
    #[must_use]
    pub fn font_name(&self, font_id: u16) -> Option<&[u8]> {
        font_name(&self.fonts, self.header.generation, font_id)
    }

    /// The character set a run's font implies (Symbol, Japanese, …), so
    /// text can be decoded per run; `None` for an unknown v4–6 font id.
    #[must_use]
    pub fn font_encoding_hint(&self, font_id: u16) -> Option<crate::FontEncoding> {
        font_encoding_hint(&self.fonts, self.header.generation, font_id)
    }

    /// The ruler of a paragraph run.
    #[must_use]
    pub fn paragraph_ruler(&self, run: &ParagraphRun) -> Option<&Ruler> {
        self.rulers.get(usize::from(run.ruler_id?))
    }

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
