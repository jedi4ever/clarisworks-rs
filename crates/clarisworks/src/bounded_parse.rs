//! Parsing under [`Limits`], plus the cheap header-only [`probe`].
//!
//! The entry points follow the probe / inspect / decode / decode-with-options vocabulary of
//! well-behaved Rust format crates: [`probe`] (is it ours?), [`crate::parse_header`] (what is
//! it?), [`crate::parse`] (trusted input) and [`parse_with`] (untrusted input).

use crate::bitmap::find_bitmaps;
use crate::byte_reader::ByteReader;
use crate::graphics::find_graphics_zones;
use crate::limits::{LimitExceeded, LimitKind, Limits};
use crate::picture::{find_pictures, QuickTimeImage};
use crate::postscript::find_postscript;
use crate::text_frame::parse_text_frame;
use crate::{parse_header, Document, ParseError};
use std::fmt;

/// Why [`parse_with`] returned no document.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitedParseError {
    /// The header is unusable (see [`parse_header`]).
    Parse(ParseError),
    /// The file passed one of the caps.
    Limit(LimitExceeded),
}

impl From<ParseError> for LimitedParseError {
    fn from(err: ParseError) -> Self {
        LimitedParseError::Parse(err)
    }
}

impl From<LimitExceeded> for LimitedParseError {
    fn from(err: LimitExceeded) -> Self {
        LimitedParseError::Limit(err)
    }
}

impl fmt::Display for LimitedParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LimitedParseError::Parse(err) => err.fmt(f),
            LimitedParseError::Limit(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for LimitedParseError {}

/// True when the bytes start with a ClarisWorks/AppleWorks header (a document or a
/// ClarisWorks 5 clip-art library). Reads at most 279 bytes.
#[must_use]
pub fn probe(bytes: &[u8]) -> bool {
    parse_header(bytes).is_ok()
}

/// What a file is, from its header alone: a document of some kind, or a clip-art library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileKind {
    /// A document (word processing, drawing, …).
    Document(crate::DocumentKind),
    /// A ClarisWorks 5 clip-art library (signature `CWLi`, File > Library).
    Library,
}

/// [`probe`] that also says what the file is; `None` when it is not ours. Reads at most
/// 279 bytes.
///
/// ```
/// let bytes = include_bytes!("../tests/fixtures/hello.cwk");
/// let kind = clarisworks::probe_kind(bytes);
/// assert_eq!(kind, Some(clarisworks::FileKind::Document(clarisworks::DocumentKind::WordProcessing)));
/// ```
#[must_use]
pub fn probe_kind(bytes: &[u8]) -> Option<FileKind> {
    let header = parse_header(bytes).ok()?;
    Some(if crate::header::has_library_signature(bytes) {
        FileKind::Library
    } else {
        FileKind::Document(header.kind)
    })
}

/// The one parsing pipeline ([`crate::parse`] calls it with [`Limits::unlimited`]). Refuses input that passes a cap in `limits` instead of
/// spending memory and time on it. Within the caps the document is identical to `parse`'s.
///
/// # Errors
///
/// [`LimitedParseError::Parse`] for an unusable header, [`LimitedParseError::Limit`] as soon
/// as a cap is passed (checked before the work it guards, or right after one structure).
pub fn parse_with(bytes: &[u8], limits: &Limits) -> Result<Document, LimitedParseError> {
    limits.check(LimitKind::FileBytes, bytes.len())?;
    let header = parse_header(bytes)?;
    let is_library = crate::header::has_library_signature(bytes);
    let reader = ByteReader::new(bytes);
    let mut text_frames: Vec<crate::TextFrame> = Vec::new();
    let mut text_bytes = 0usize;
    for offset in reader.find_tags(*b"DSET") {
        let Some(frame) = parse_text_frame(&reader, offset, header.generation) else {
            continue;
        };
        limits.check(LimitKind::TextFrames, text_frames.len() + 1)?;
        text_bytes = text_bytes.saturating_add(frame.text.len());
        limits.check(LimitKind::TextBytes, text_bytes)?;
        text_frames.push(frame);
    }
    let mut pictures = find_pictures(&reader, bytes.len());
    let record_offsets =
        crate::picture::add_record_pictures(&mut pictures, &reader, bytes.len(), header.generation);
    limits.check(LimitKind::Pictures, pictures.len())?;
    let largest_image = pictures
        .iter()
        .filter_map(|p| p.quicktime.as_ref())
        .map(QuickTimeImage::pixels)
        .max();
    limits.check(
        LimitKind::QuickTimePixels,
        usize::try_from(largest_image.unwrap_or(0)).unwrap_or(usize::MAX),
    )?;
    let mut graphics = find_graphics_zones(&reader, header.generation, &text_frames, limits)?;
    let (mut spreadsheets, mut databases) = crate::table::find_tables(&reader, header.generation_byte);
    let styles = crate::style::parse_styles(&reader, bytes.len(), header.generation, is_library);
    crate::table::resolve_cell_styles(&mut spreadsheets, &styles, header.generation_byte);
    crate::graphics::resolve_chart_fonts(&mut graphics, &styles);
    for db in &mut databases {
        db.record_pictures = crate::picture::record_picture_indexes(&pictures, &record_offsets);
    }
    for db in databases.iter_mut().filter(|db| !db.layouts.is_empty()) {
        db.layout_fields = crate::table::read_layout_fields(&reader, &graphics, header.generation);
        crate::table::resolve_layout_fields(&mut db.layout_fields, &styles);
    }
    crate::style::resolve_rulers(&mut text_frames, &styles, header.generation);
    crate::style::resolve_run_fonts(&mut text_frames, &styles, header.generation);
    let marks = crate::marks::parse_marks(&reader, bytes.len(), header.generation);
    limits.check(LimitKind::Marks, marks.len())?;
    let presentation = (header.kind == crate::DocumentKind::Presentation)
        .then(|| crate::presentation::parse_presentation(&reader, limits.max_slides))
        .flatten();
    let library = if is_library {
        crate::library::parse_library(&reader, &graphics, limits)?
    } else {
        None
    };
    Ok(Document {
        header,
        library,
        spreadsheets,
        databases,
        page: styles.page,
        fonts: styles.fonts,
        rulers: styles.rulers,
        styles: styles.sheet,
        gradients: styles.gradients,
        text_frames,
        pictures,
        graphics,
        bitmaps: find_bitmaps(&reader, header.generation),
        postscript: find_postscript(&reader, bytes),
        summary: (!is_library)
            .then(|| crate::summary::parse_summary(&reader, header.generation))
            .flatten(),
        marks,
        aw6_tables: if header.generation == crate::Generation::AppleWorks6 {
            crate::aw6_table::find_aw6_tables(&reader)
        } else {
            Vec::new()
        },
        presentation,
        origin: crate::origin::parse_origin(&reader, bytes),
    })
}
