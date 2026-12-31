//! Page setup from the document header area: page size and margins from
//! the `DocHeader`, header/footer zones and page counts from the `DocInfo`,
//! the printer's view from the print record.
//!
//! - `DocHeader` at offset 8 (v5–6: after 12 more bytes): word 1, a memory pointer, 4 zero
//!   bytes, page height and width, margins top, left, bottom, right (i16 points). libmwaw
//!   `ClarisWksDocument::readDocHeader` applies the 12-byte prefix to v6 only; corpus: it is
//!   present in all 273 v5 files too.
//! - `DocInfo` (352 bytes v1, 372 v2–5, 374 v6) ends where the first `DSET`
//!   zone starts (corpus: 349 of 349): header zone id at +16, footer zone
//!   id at +20, pages across and down at +30, +32. libmwaw
//!   `ClarisWksDocument::readDocInfo`.
//!
//! Layout in `docs/format/page-setup.md`.

pub use super::margins::Margins;
use super::print_info::{find_print_record, FoundPrintRecord, PrintRecord};
use crate::byte_reader::ByteReader;
use crate::table::DateFormat;
use crate::Generation;
use serde::Serialize;

/// The document's page layout.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PageSetup {
    /// Paper width in points.
    pub width_pt: f32,
    /// Paper height in points.
    pub height_pt: f32,
    /// Page margins.
    pub margins: Margins,
    /// Zone id of the header text frame, if the document has one.
    pub header_zone: Option<u16>,
    /// Zone id of the footer text frame, if the document has one.
    pub footer_zone: Option<u16>,
    /// Page grid from the `DocInfo` (`None` when it does not validate).
    pub pages_across: Option<u16>,
    /// Pages down in the page grid (see `pages_across`).
    pub pages_down: Option<u16>,
    /// The print record, when it validates.
    pub print: Option<PrintRecord>,
    /// The top and left margin stored a second time (`DocHeader` +22); equal to `margins`
    /// in all but one public file, a database whose AppleWorks print starts there.
    pub margins_again: Option<(f32, f32)>,
    /// The format date fields print in (Preferences > Text), generations 5–6.
    pub date_format: Option<DateFormat>,
}

impl PageSetup {
    /// Width of the printable area (paper minus left and right margins).
    #[must_use]
    pub fn text_width(&self) -> f32 {
        self.width_pt - self.margins.left - self.margins.right
    }

    /// Height of the printable area (paper minus top and bottom margins).
    #[must_use]
    pub fn text_height(&self) -> f32 {
        self.height_pt - self.margins.top - self.margins.bottom
    }

    /// US Letter with half-inch margins, for files whose `DocHeader` does not validate.
    #[must_use]
    pub fn letter() -> PageSetup {
        let half_inch = 36.0;
        PageSetup {
            width_pt: 612.0,
            height_pt: 792.0,
            margins: Margins {
                top: half_inch,
                left: half_inch,
                bottom: half_inch,
                right: half_inch,
            },
            header_zone: None,
            footer_zone: None,
            pages_across: None,
            pages_down: None,
            print: None,
            margins_again: None,
            date_format: None,
        }
    }
}

/// Where the header-area structures start and end, for the other readers.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeaderArea {
    pub doc_header: usize,
    pub doc_info: Option<usize>,
    pub print: Option<FoundPrintRecord>,
}

/// The `DocHeader` offset for a generation.
#[must_use]
pub fn doc_header_offset(generation: Generation) -> usize {
    match generation {
        Generation::ClarisWorks5 | Generation::AppleWorks6 => 8 + 12,
        _ => 8,
    }
}

fn doc_info_size(generation: Generation) -> usize {
    match generation {
        Generation::ClarisWorks1 => 352,
        Generation::AppleWorks6 => 374,
        _ => 372,
    }
}

/// Bytes of the `DocHeader` fields read here.
const DOC_HEADER_FIELDS: usize = 22;

/// Locates the `DocInfo` and the print record.
pub fn find_header_area(reader: &ByteReader, generation: Generation) -> HeaderArea {
    let doc_header = doc_header_offset(generation);
    let first_zone = reader.find_tags(*b"DSET").next();
    let doc_info = first_zone
        .and_then(|zone| zone.checked_sub(doc_info_size(generation)))
        .filter(|at| *at >= doc_header + DOC_HEADER_FIELDS);
    let print = doc_info.and_then(|at| find_print_record(reader, doc_header + DOC_HEADER_FIELDS, at));
    HeaderArea {
        doc_header,
        doc_info,
        print,
    }
}

/// Reads the page setup; `None` when the `DocHeader` does not validate: positive paper larger
/// than the margins, none below minus the paper size (`docs/format/page-setup.md`).
pub fn parse_page_setup(reader: &ByteReader, area: &HeaderArea) -> Option<PageSetup> {
    let at = area.doc_header;
    if reader.u16_at(at)? != 1 {
        return None;
    }
    let value = |i: usize| {
        reader
            .u16_at(at + 10 + 2 * i)
            .map(|v| i16::from_be_bytes(v.to_be_bytes()))
    };
    let (height, width) = (value(0)?, value(1)?);
    let [top, left, bottom, right] = [value(2)?, value(3)?, value(4)?, value(5)?];
    let within = |margin: i16, paper: i16| i32::from(margin) > -i32::from(paper);
    let margins_ok =
        within(top, height) && within(bottom, height) && within(left, width) && within(right, width);
    if !margins_ok
        || i32::from(height) <= i32::from(top) + i32::from(bottom)
        || i32::from(width) <= i32::from(left) + i32::from(right)
    {
        return None;
    }
    let info = area.doc_info.and_then(|offset| read_doc_info(reader, offset));
    Some(PageSetup {
        width_pt: f32::from(width),
        height_pt: f32::from(height),
        margins: Margins {
            top: f32::from(top),
            left: f32::from(left),
            bottom: f32::from(bottom),
            right: f32::from(right),
        },
        header_zone: info.and_then(|i| i.header_zone),
        footer_zone: info.and_then(|i| i.footer_zone),
        pages_across: info.map(|i| i.pages_across),
        pages_down: info.map(|i| i.pages_down),
        print: area.print.map(|found| found.record),
        margins_again: Some((f32::from(value(6)?), f32::from(value(7)?))),
        date_format: None,
    })
}

#[derive(Clone, Copy)]
struct DocInfo {
    header_zone: Option<u16>,
    footer_zone: Option<u16>,
    pages_across: u16,
    pages_down: u16,
}

/// Zone ids must not be negative and both page counts at least 1.
fn read_doc_info(reader: &ByteReader, at: usize) -> Option<DocInfo> {
    let value = |field: usize| {
        reader
            .u16_at(at + field)
            .map(|v| i16::from_be_bytes(v.to_be_bytes()))
    };
    let zone = |id: i16| u16::try_from(id).ok().filter(|id| *id > 0);
    let (header, footer) = (value(16)?, value(20)?);
    let pages_across = u16::try_from(value(30)?).ok().filter(|n| *n >= 1)?;
    let pages_down = u16::try_from(value(32)?).ok().filter(|n| *n >= 1)?;
    if header < 0 || footer < 0 {
        return None;
    }
    Some(DocInfo {
        header_zone: zone(header),
        footer_zone: zone(footer),
        pages_across,
        pages_down,
    })
}
