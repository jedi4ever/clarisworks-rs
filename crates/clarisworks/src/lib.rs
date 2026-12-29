//! Parser for ClarisWorks and AppleWorks (Mac/Windows) `.cwk` documents.
//!
//! The format was never published; the layout used here comes from the
//! sources listed in `docs/learnings/prior-art.md`, mainly libmwaw.
//!
//! ```no_run
//! let bytes = std::fs::read("letter.cwk").unwrap();
//! let doc = clarisworks::parse(&bytes).unwrap();
//! println!("{}", doc.plain_text(clarisworks::Encoding::MacRoman));
//! ```

mod bitmap;
mod bounded_parse;
mod byte_reader;
mod char_run;
mod document;
mod encoding;
mod encoding_detection;
mod error;
mod frame_position;
mod graphics;
mod header;
mod inline_pictures;
mod layout;
mod limits;
mod marks;
mod picture;
mod picture_source;
mod plain_text;
mod postscript;
mod run_decoding;
mod stored_columns;
mod style;
mod summary;
mod table;
mod text_blocks;
mod text_frame;
mod text_section;
mod token;

pub use bitmap::Bitmap;
pub use bounded_parse::{parse_with, probe, LimitedParseError};
pub use char_run::{CharRun, Face};
pub use document::{parse, Document};
pub use encoding::Encoding;
pub use encoding_detection::EncodingChoice;
pub use error::ParseError;
pub use frame_position::FramePosition;
pub use graphics::{
    is_two_colour_pattern, pattern_rows, wallpaper_colour, FillKind, GraphicObject, GraphicStyle,
    GraphicsZone, ObjectKind, Point, PolygonPoint, Rect, Wrap, ZoneKind,
};
pub use header::{parse_header, DocumentKind, Generation, Header};
pub use layout::{body_reading_order, text_reading_order, PageLayout, PlacedObject, TextPiece};
pub use limits::{LimitExceeded, LimitKind, Limits};
pub use marks::{Mark, MarkAnchor, MarkKind};
pub use picture::{Frame, Picture, PictureFormat, PictureKind, QuickTimeImage};
pub use picture_source::{at_source_resolution, source_frame};
pub use postscript::PostScript;
pub use run_decoding::decode_runs;
pub use stored_columns::StoredColumn;
pub use style::{decode_symbol, symbol_char};
pub use style::{
    font_encoding, mac_font_name, palette_color, Alignment, FontEncoding, FontName, LineSpacing, ListLabel,
    ListStyle, Margins, PageSetup, ParagraphRun, PrintRecord, Rgb, Ruler, StyleDef, StyleName, StyleSheet,
    TabAlignment, TabStop,
};
pub use style::{Gradient, GradientShape, GraphStyle};
pub use summary::DocumentSummary;
pub use table::{
    column_name, function_name, BinaryOp, Cell, CellAlignment, CellFormat, CellRef, CellValue, Database,
    DatabaseField, DateFormat, Expr, FieldKind, NumberFormat, Spreadsheet, TimeFormat, UnaryOp,
};
pub use text_frame::TextFrame;
pub use text_section::{TextSection, MAX_SECTION_COLUMNS};
pub use token::{Token, TokenKind};
