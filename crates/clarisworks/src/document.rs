//! The parsed document: header plus every text frame found in the file.

use crate::byte_reader::ByteReader;
use crate::picture::find_pictures;
use crate::text_frame::parse_text_frame;
use crate::{
    parse_header, plain_text, Database, DocumentKind, Encoding, FramePosition, Header, ParseError, Picture,
    Spreadsheet, TextFrame,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Document {
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Spreadsheets (the document's own and spreadsheet frames) in file order.
    pub spreadsheets: Vec<Spreadsheet>,
    /// Databases in file order.
    pub databases: Vec<Database>,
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
    let (spreadsheets, databases) = crate::table::find_tables(&reader, header.generation_byte);
    Ok(Document {
        header,
        text_frames,
        pictures,
        spreadsheets,
        databases,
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

    /// The body text; for a spreadsheet or database document its own table
    /// as tab-separated rows; else every frame joined in file order.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        if let Some(table) = self.main_table_text(encoding) {
            return table;
        }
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
