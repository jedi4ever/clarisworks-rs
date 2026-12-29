//! The parsed document: header plus every text frame found in the file.

use crate::plain_text::Renderer;
use crate::style::{font_encoding_hint, font_name};
use crate::{
    parse_with, Bitmap, Database, DocumentKind, Encoding, FontName, FramePosition, Header, LimitedParseError,
    Limits, PageSetup, ParagraphRun, ParseError, Picture, PostScript, Ruler, Spreadsheet, StyleSheet,
    TextFrame, ZoneSummary,
};
use serde::Serialize;

/// A parsed document. Not `Eq`: page setup, rulers and cell numbers hold floats.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
    /// Spreadsheets (the document's own and spreadsheet frames) in file order.
    pub spreadsheets: Vec<Spreadsheet>,
    /// Databases in file order.
    pub databases: Vec<Database>,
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
    match parse_with(bytes, &Limits::unlimited()) {
        Ok(doc) => Ok(doc),
        Err(LimitedParseError::Parse(err)) => Err(err),
        Err(LimitedParseError::Limit(_)) => unreachable!("unlimited parsing passed a limit"),
    }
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

    /// For a spreadsheet or database document its own table as tab-separated rows; else
    /// the body text with footnotes, merge fields and inline text boxes; without a body,
    /// every frame no token shows, joined in file order.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        if let Some(table) = self.main_table_text(encoding) {
            return table;
        }
        Renderer::new(&self.text_frames, &self.zones, encoding)
            .with_symbol_fonts(self.symbol_font_ids())
            .document()
    }

    /// Font ids of the runs set in the Symbol font.
    fn symbol_font_ids(&self) -> Vec<u16> {
        let mut ids: Vec<u16> = self
            .text_frames
            .iter()
            .flat_map(|f| &f.runs)
            .map(|run| run.font_id)
            .filter(|id| self.font_encoding_hint(*id) == Some(crate::FontEncoding::Symbol))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// The document's own table (zone 1) as text, for spreadsheet and database documents.
    fn main_table_text(&self, encoding: Encoding) -> Option<String> {
        match self.header.kind {
            DocumentKind::Spreadsheet => self.main_spreadsheet().map(|s| s.to_text(encoding)),
            DocumentKind::Database => self.main_database().map(|d| d.to_text(encoding)),
            _ => None,
        }
    }

    /// The spreadsheet of a spreadsheet document (zone 1).
    #[must_use]
    pub fn main_spreadsheet(&self) -> Option<&Spreadsheet> {
        self.spreadsheets.iter().find(|s| s.zone_id == 1)
    }

    /// The database of a database document (zone 1).
    #[must_use]
    pub fn main_database(&self) -> Option<&Database> {
        self.databases.iter().find(|d| d.zone_id == 1)
    }
}
