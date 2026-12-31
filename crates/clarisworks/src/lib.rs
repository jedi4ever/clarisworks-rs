//! Parser for ClarisWorks and AppleWorks (Mac/Windows) `.cwk` documents, generations 1 to 6.
//!
//! The format was never published; the layout used here comes from the sources listed in
//! `docs/learnings/prior-art.md`, mainly libmwaw, and is described in `docs/format/`. The
//! developer guide is `docs/library.md`; to lay documents out on pages or write PDF, HTML or
//! Markdown, use the `clarisworks-render` crate on top of this one.
//!
//! # Use
//!
//! Hand the file's bytes to [`parse_with`] with [`Limits::default`] (the caps for untrusted
//! input; [`parse`] applies none), then read the [`Document`]: its [`Header`] (generation and
//! [`DocumentKind`]), [`TextFrame`]s with their [`CharRun`]s and rulers, [`Spreadsheet`]s and
//! [`Database`]s, [`Picture`]s, [`GraphicsZone`]s, [`Mark`]s and the [`DocumentSummary`].
//! Text is stored as bytes in an encoding the file does not name: pick an [`Encoding`] or
//! let [`Document::detect_encoding`] guess.
//!
//! ```
//! use clarisworks::{parse_with, DocumentKind, Limits};
//!
//! let bytes = include_bytes!("../tests/fixtures/hello.cwk");
//! let doc = parse_with(bytes, &Limits::default()).expect("a ClarisWorks file");
//! assert_eq!(doc.header.kind, DocumentKind::WordProcessing);
//!
//! let text = doc.plain_text(doc.detect_encoding());
//! assert!(text.starts_with("Hello from ClarisWorks."));
//! ```
//!
//! [`probe`] tells a ClarisWorks file from anything else after reading at most 279 bytes, and
//! [`parse_header`] reads only the header:
//!
//! ```
//! let bytes = include_bytes!("../tests/fixtures/hello.cwk");
//! assert!(clarisworks::probe(bytes));
//! let header = clarisworks::parse_header(bytes).unwrap();
//! assert_eq!(header.generation, clarisworks::Generation::AppleWorks6);
//! assert!(!clarisworks::probe(b"%PDF-1.7"));
//! ```
//!
//! # Safety
//!
//! Input is treated as hostile: no `unsafe` code (`unsafe_code = "forbid"`), every read is
//! bounds-checked and returns `None` past the end, structures that do not validate are
//! skipped rather than guessed, and [`Limits`] caps the input size (512 MiB by default) and
//! the number of structures kept. The parser is fuzzed (`docs/fuzzing.md`).

#![warn(missing_docs)]

mod aw6_table;
mod bitmap;
mod bounded_parse;
mod byte_reader;
mod char_run;
mod document;
mod document_facts;
mod encoding;
mod encoding_detection;
mod error;
mod frame_position;
mod graphics;
mod header;
mod inline_pictures;
mod layout;
mod library;
mod limits;
mod marks;
mod open;
mod origin;
mod picture;
mod picture_source;
mod plain_text;
mod postscript;
mod presentation;
mod pronom;
mod run_decoding;
mod stored_columns;
mod style;
mod summary;
mod table;
mod table_list;
mod text_blocks;
mod text_frame;
mod text_section;
mod token;

pub use aw6_table::{Aw6Border, Aw6Cell, Aw6Table};
pub use bitmap::Bitmap;
pub use bounded_parse::{parse_with, probe, probe_kind, FileKind, LimitedParseError};
pub use char_run::{CharRun, Face};
pub use document::{parse, Document};
pub use encoding::Encoding;
pub use encoding_detection::EncodingChoice;
pub use error::ParseError;
pub use frame_position::FramePosition;
pub use graphics::{
    is_two_colour_pattern, pattern_rows, wallpaper_colour, Chart, ChartAxis, ChartSeries, ChartText,
    FillKind, GraphicObject, GraphicStyle, GraphicsZone, ObjectKind, Point, PolygonPoint, Rect, Wrap,
    ZoneKind,
};
pub use header::{parse_header, DocumentKind, Generation, Header};
pub use layout::{body_reading_order, text_reading_order, DrawingGrid, PageLayout, PlacedObject, TextPiece};
pub use layout::{LibrarySheetCell, LibrarySheetPage};
pub use library::{Library, LibraryEntry, LibraryEntryKind};
pub use limits::{LimitExceeded, LimitKind, Limits};
pub use marks::{Mark, MarkAnchor, MarkKind};
pub use open::{open, open_bytes, open_with, Error};
pub use origin::{product_name, Origin, Platform};
pub use picture::{
    pict_text, Frame, PictText, PictTextRun, Picture, PictureFormat, PictureKind, QuickTimeImage,
};
pub use picture_source::{at_source_resolution, source_frame};
pub use postscript::PostScript;
pub use presentation::{Presentation, Slide, SlideEntry};
pub use run_decoding::decode_runs;
pub use stored_columns::StoredColumn;
pub use style::{decode_font_text, decode_symbol, font_char, symbol_char};
pub use style::{
    font_encoding, mac_font_name, palette_color, Alignment, FontEncoding, FontName, LineSpacing, ListLabel,
    ListStyle, Margins, PageSetup, ParagraphRun, PrintRecord, Rgb, Ruler, StyleDef, StyleName, StyleSheet,
    TabAlignment, TabStop,
};
pub use style::{CharStyle, Ksen, KsenLine, MAX_STYLE_DEPTH};
pub use style::{Gradient, GradientShape, GraphStyle};
pub use style::{SETS_BOLD, SETS_COLOR, SETS_FACE, SETS_FONT, SETS_ITALIC, SETS_SIZE, SETS_UNDERLINE};
pub use summary::DocumentSummary;
pub use table::{
    column_name, function_name, BinaryOp, Cell, CellAlignment, CellFormat, CellRange, CellRef, CellValue,
    Database, DatabaseField, DatabaseLayout, DateFormat, Expr, FieldKind, LayoutField, LayoutPart,
    NumberFormat, PartKind, SheetPrint, Spreadsheet, TimeFormat, UnaryOp, BORDER_BOTTOM, BORDER_LEFT,
    BORDER_RIGHT, BORDER_TOP,
};
pub use table_list::Table;
pub use text_frame::TextFrame;
pub use text_section::{TextSection, MAX_SECTION_COLUMNS};
pub use token::{Token, TokenKind};
