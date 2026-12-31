//! Document styles and page setup: what a renderer needs to lay out text.
//! Decisions: ADR 0013; format notes: `docs/format/page-setup.md`,
//! `docs/format/styles.md`.

mod char_style;
mod colors;
mod date_preference;
mod dingbat_tables;
mod dingbats;
mod end_table;
mod font_encoding;
mod font_table;
mod gradient;
mod gradient_defaults;
mod graph_style;
mod ksen;
mod list_label;
mod margins;
mod math_charset;
mod page_numbering;
mod page_setup;
mod paragraph_run;
mod print_info;
mod print_scale;
mod printed_paper;
mod record_list;
mod ruler;
mod run_style;
mod style_chain;
mod style_sheet;
mod style_zone;
mod symbol_charset;

pub use char_style::{
    CharStyle, SETS_BOLD, SETS_COLOR, SETS_FACE, SETS_FONT, SETS_ITALIC, SETS_SIZE, SETS_UNDERLINE,
};
pub use colors::{palette_color, Rgb};
pub use dingbats::{decode_font_text, font_char, has_own_charset};
pub(crate) use end_table::find_zone;
pub use font_encoding::{font_encoding, FontEncoding};
pub use font_table::{mac_font_name, FontName};
pub use gradient::{Gradient, GradientShape, BUILT_IN_GRADIENTS};
pub use gradient_defaults::built_in_gradient;
pub use graph_style::GraphStyle;
pub use ksen::{Ksen, KsenLine};
pub use list_label::{ListLabel, ListStyle};
pub(crate) use math_charset::{is_math_font, math_char};
pub use page_setup::{Margins, PageSetup};
pub use paragraph_run::{parse_paragraph_runs, ParagraphRun};
pub use print_info::PrintRecord;
pub(crate) use record_list::{read_record_list, RecordList};
pub use ruler::{Alignment, LineSpacing, Ruler, TabAlignment, TabStop};
pub use run_style::{resolve_run_font, resolve_run_fonts};
pub use style_chain::MAX_STYLE_DEPTH;
pub use style_sheet::{StyleDef, StyleName, StyleSheet};
pub use symbol_charset::{decode_symbol, symbol_char};

use crate::byte_reader::ByteReader;
use crate::{Generation, TextFrame};
use page_setup::{find_header_area, parse_page_setup, HeaderArea};

use ruler::{parse_ruler, ruler_size};

/// Everything this module decodes, before it is spread over `Document`.
#[derive(Debug, Default)]
pub struct Styles {
    pub page: Option<PageSetup>,
    pub fonts: Vec<FontName>,
    pub rulers: Vec<Ruler>,
    pub sheet: StyleSheet,
    /// Spreadsheet cell formats (`CELL` list, v4–6); style definitions index it.
    pub cell_formats: Vec<crate::CellFormat>,
    /// The document's own gradients (ids 32 and up).
    pub gradients: Vec<Gradient>,
}

/// Reads page setup, font names, rulers and named styles.
/// A clip-art library (`library`) has no document header and keeps its style lists right
/// after its own header.
pub fn parse_styles(reader: &ByteReader, file_len: usize, generation: Generation, library: bool) -> Styles {
    let area = find_header_area(reader, generation);
    let page = (!library)
        .then(|| parse_page_setup(reader, &area))
        .flatten()
        .map(|page| PageSetup {
            date_format: date_preference::date_format(reader, generation),
            first_page_number: page_numbering::first_page_number(reader, generation),
            ..page
        });
    let zone = if library {
        style_zone::read_library_style_zone(reader)
    } else {
        style_zone::read_style_zone(reader, file_len, generation)
    };
    let (fonts, rulers) = match generation {
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => (
            font_table::find_zone_font_names(reader),
            header_rulers(reader, &area, generation),
        ),
        _ => (
            zone.list(*b"FNTM")
                .and_then(font_table::parse_style_font_names)
                .unwrap_or_default(),
            zone.list(*b"RULR")
                .map(|list| rulers_of(&list.records, generation))
                .unwrap_or_default(),
        ),
    };
    let sheet = style_sheet::parse_style_sheet(&zone, generation);
    let gradients = zone
        .find(gradient::is_gradient_list)
        .map(gradient::parse_gradient_list)
        .unwrap_or_default();
    let cell_formats = zone
        .list(*b"CELL")
        .map(crate::table::parse_cell_formats)
        .unwrap_or_default();
    Styles {
        page,
        fonts,
        rulers,
        sheet,
        cell_formats,
        gradients,
    }
}

/// All rulers of a list, or none if one record fails (ids are positions).
fn rulers_of(records: &[&[u8]], generation: Generation) -> Vec<Ruler> {
    records
        .iter()
        .map(|record| parse_ruler(record, generation))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

/// v1–3 keep their rulers in an exact record list that ends where the
/// print record starts (libmwaw `ClarisWksText::readParagraphs`; corpus:
/// 17 of 17 v1–2 files).
fn header_rulers(reader: &ByteReader, area: &HeaderArea, generation: Generation) -> Vec<Ruler> {
    let Some(print) = area.print else {
        return Vec::new();
    };
    (area.doc_header..print.offset)
        .filter(|at| {
            reader
                .u32_at(*at)
                .is_some_and(|len| at + 4 + len as usize == print.offset)
        })
        .find_map(|at| {
            let list = read_record_list(reader, at, true)?;
            let size_ok = list
                .records
                .first()
                .is_some_and(|r| r.len() == ruler_size(generation));
            size_ok.then(|| rulers_of(&list.records, generation))
        })
        .unwrap_or_default()
}

/// Fills `ruler_id` of every paragraph run: v1–3 references are ruler
/// indexes, v4–6 references go through the style lookup.
pub fn resolve_rulers(frames: &mut [TextFrame], styles: &Styles, generation: Generation) {
    let direct = matches!(generation, Generation::ClarisWorks1 | Generation::ClarisWorks2To3);
    for run in frames.iter_mut().flat_map(|frame| frame.paragraphs.iter_mut()) {
        let ruler = if direct {
            Some(run.style_ref)
        } else {
            styles.sheet.style(run.style_ref).map(|style| style.ruler_id)
        };
        run.ruler_id = ruler
            .and_then(|id| u16::try_from(id).ok())
            .filter(|id| usize::from(*id) < styles.rulers.len());
    }
}

/// The name of a run's font: v4–6 ids index the font table; v1–3 ids are
/// Mac font numbers, looked up in the `FNTM` zone, then the classic names.
#[must_use]
pub fn font_name(fonts: &[FontName], generation: Generation, font_id: u16) -> Option<&[u8]> {
    match generation {
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => fonts
            .iter()
            .find(|font| font.id == font_id)
            .map(|font| font.name.as_slice())
            .or_else(|| mac_font_name(font_id)),
        _ => fonts.get(usize::from(font_id)).map(|font| font.name.as_slice()),
    }
}

/// The encoding a run's font implies (see `font_encoding`); `None` when a
/// v4–6 id is outside the font table.
#[must_use]
pub fn font_encoding_hint(fonts: &[FontName], generation: Generation, font_id: u16) -> Option<FontEncoding> {
    let number = match generation {
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => font_id,
        _ => fonts.get(usize::from(font_id))?.id,
    };
    Some(font_encoding(number, font_name(fonts, generation, font_id)))
}
