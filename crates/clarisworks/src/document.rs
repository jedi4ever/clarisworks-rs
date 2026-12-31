//! The parsed document: header plus every structure found in the file.

use crate::layout::{body_reading_order, layout_pages, text_reading_order, PageLayout, PlacedObject};
use crate::plain_text::render_pieces;
use crate::style::{font_encoding_hint, font_name};
use crate::{
    parse_with, Bitmap, Database, DocumentKind, Encoding, FontName, FramePosition, Gradient, GraphicsZone,
    Header, LimitedParseError, Limits, PageSetup, ParagraphRun, ParseError, Picture, PostScript, Ruler,
    Spreadsheet, StyleSheet, TextFrame,
};
use serde::Serialize;

/// A parsed document. Not `Eq`: page setup, rulers, cell numbers and graphics hold floats.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Document {
    /// Generation and document kind from the file header.
    pub header: Header,
    /// Text frames in file order.
    pub text_frames: Vec<TextFrame>,
    /// Pictures (embedded and the saved preview) in file order.
    pub pictures: Vec<Picture>,
    /// Graphics zones (drawing layer, master pages, groups, inline graphics) in file order.
    pub graphics: Vec<GraphicsZone>,
    /// Painting bitmaps (bitmap `DSET` zones) in file order.
    pub bitmaps: Vec<Bitmap>,
    /// Embedded EPS programs in file order.
    pub postscript: Vec<PostScript>,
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
    /// Title, author, keywords… (v4–6 Document Info), when any is set.
    pub summary: Option<crate::DocumentSummary>,
    /// The document's own gradients, ids 32 and up (see [`Document::gradient`]).
    pub gradients: Vec<Gradient>,
    /// Bookmarks and links (v5 `MARK` zone), in file order.
    pub marks: Vec<crate::Mark>,
    /// AppleWorks 6 tables (Table > Insert Table…), in file order.
    pub aw6_tables: Vec<crate::Aw6Table>,
    /// An AppleWorks 6 presentation's slides, master slides and notes pages.
    pub presentation: Option<crate::Presentation>,
    /// The versions that saved and created the file and its platform (`docs/format/header.md`).
    pub origin: crate::Origin,
    /// A ClarisWorks 5 clip-art library's entries (files with the `CWLi` signature).
    pub library: Option<crate::Library>,
}

/// Parses a whole file. Unknown or damaged zones are skipped, never guessed.
///
/// # Errors
///
/// Fails only when the header is unusable (see [`crate::parse_header`]).
pub fn parse(bytes: &[u8]) -> Result<Document, ParseError> {
    match parse_with(bytes, &Limits::unlimited()) {
        Ok(doc) => Ok(doc),
        Err(LimitedParseError::Parse(err)) => Err(err),
        Err(LimitedParseError::Limit(_)) => unreachable!("unlimited parsing passed a limit"),
    }
}

impl Document {
    /// The fill of a styled cell: its style (a lookup id) → style definition → `GRPH`
    /// record; `None` when any link is missing or the style has no fill.
    #[must_use]
    pub fn cell_fill(&self, style: i16) -> Option<crate::Rgb> {
        let graphic = usize::try_from(self.styles.style(style)?.graphic_id).ok()?;
        self.styles.graphics.get(graphic)?.fill(self.header.generation)
    }

    /// Gradient `id` of a graphic style: built-in for ids below 32, else the document's own.
    #[must_use]
    pub fn gradient(&self, id: u8) -> Option<Gradient> {
        match id.checked_sub(crate::style::BUILT_IN_GRADIENTS) {
            None => crate::style::built_in_gradient(id),
            Some(own) => self.gradients.get(usize::from(own)).cloned(),
        }
    }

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

    /// The bookmark with mark id `id`.
    #[must_use]
    pub fn bookmark(&self, id: u16) -> Option<&crate::Mark> {
        self.marks
            .iter()
            .find(|m| m.id == id && m.kind == crate::MarkKind::Bookmark)
    }

    /// The marks anchored in the text of frame `zone_id`.
    pub fn text_marks(&self, zone_id: u16) -> impl Iterator<Item = &crate::Mark> {
        self.marks
            .iter()
            .filter(move |m| m.text_range().is_some_and(|(zone, _, _)| zone == zone_id))
    }

    /// The body text frame (zone 1), if the document has one.
    #[must_use]
    pub fn main_text_frame(&self) -> Option<&TextFrame> {
        self.text_frames
            .iter()
            .find(|f| f.position == FramePosition::Main)
    }

    /// Spreadsheet and database documents: their own table as tab-separated
    /// rows. Word processing and drawings: every text zone in the zone
    /// graph's reading order (headers and footers, page-placed frames, the
    /// body, then the rest; ADR 0014) with footnotes `[n]`, merge fields
    /// `«name»` and inline text boxes. Presentations: slide by slide, each
    /// slide's text boxes then its notes (as libmwaw's `mwaw2text`). Other
    /// kinds: the body, or every frame no token shows.
    #[must_use]
    pub fn plain_text(&self, encoding: Encoding) -> String {
        if let Some(library) = &self.library {
            return crate::library::library_text(self, library, encoding);
        }
        if let Some(table) = self.main_table_text(encoding) {
            return table;
        }
        let pieces = match self.header.kind {
            DocumentKind::WordProcessing | DocumentKind::Drawing => text_reading_order(self),
            DocumentKind::Presentation => {
                crate::layout::slide_reading_order(self).unwrap_or_else(|| body_reading_order(self))
            }
            _ => body_reading_order(self),
        };
        render_pieces(self, &pieces, encoding)
    }

    /// Every page with its placed objects (shapes, pictures, text frames,
    /// groups flattened) in absolute page coordinates, back to front. The
    /// page size comes from [`Document::page`] (US Letter when unknown).
    #[must_use]
    pub fn layout(&self) -> Vec<PageLayout> {
        layout_pages(self)
    }

    /// The page grid a drawing prints (pages across and down, each a cell of the canvas,
    /// ADR 0041); `None` for other documents or when the `DocInfo` did not validate.
    #[must_use]
    pub fn drawing_grid(&self) -> Option<crate::layout::DrawingGrid> {
        crate::layout::drawing_grid(self)
    }

    /// The objects of graphics zone `zone_id` (nested groups flattened) in the zone's own
    /// coordinates, back to front: a database layout's objects (`DatabaseLayout`), which the
    /// renderer places once per page or once per record.
    #[must_use]
    pub fn zone_objects(&self, zone_id: u16) -> Vec<PlacedObject> {
        crate::layout::zone_objects(self, zone_id)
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
