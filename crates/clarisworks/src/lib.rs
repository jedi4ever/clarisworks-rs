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

mod byte_reader;
mod char_run;
mod document;
mod encoding;
mod error;
mod frame_position;
mod header;
mod picture;
mod plain_text;
mod style;
mod text_blocks;
mod text_frame;

pub use char_run::{CharRun, Face};
pub use document::{parse, Document};
pub use encoding::Encoding;
pub use error::ParseError;
pub use frame_position::FramePosition;
pub use header::{parse_header, DocumentKind, Generation, Header};
pub use picture::{Frame, Picture, PictureKind};
pub use style::{
    font_encoding, mac_font_name, palette_color, Alignment, FontEncoding, FontName, LineSpacing, Margins,
    PageSetup, ParagraphRun, PrintRecord, Rgb, Ruler, StyleDef, StyleName, StyleSheet, TabAlignment, TabStop,
};
pub use text_frame::TextFrame;
