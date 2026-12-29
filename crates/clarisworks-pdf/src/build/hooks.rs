//! Extension points where model data from other parser areas plugs into rendering.
//!
//! Each function here is the single place one source of document data enters the
//! renderer. Today they return defaults (US Letter, black text, plain rulers, nothing
//! placed); when the parser gains the data, only the body of the matching function changes.
//! The list with the model fields each one waits for is in `docs/specs/pdf-rendering.md`.

use super::bitmaps::painting_items;
use super::page_setup::geometry_from_setup;
use super::ruler_format::{format_from_ruler, ruler_at};
use super::table_grid::main_table_grid;
use super::table_layout::grid_items;
use super::tokens::token_string;
pub use super::tokens::PageNumbers;
use super::PlacedItem;
use crate::fonts::{classic_font_name, family_for_font_name};
use crate::layout::TextMeasure;
use crate::model::{PageSize, Rect};
use crate::style::{FontFamily, ParagraphFormat, Rgb};
use clarisworks::{CharRun, Document, Encoding, FramePosition, Generation, Picture, PictureKind, TextFrame};

/// Page size and the body's content area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    pub size: PageSize,
    /// The body text area (page minus margins).
    pub content: Rect,
}

/// US Letter, the default page of US-English ClarisWorks.
pub const US_LETTER: PageSize = PageSize {
    width: 612.0,
    height: 792.0,
};
/// One inch, ClarisWorks' default margin on every side.
pub const DEFAULT_MARGIN: f32 = 72.0;

/// HOOK(page setup): page size and margins from `Document.page`; US Letter with 1-inch
/// margins when there is none or it is not sane (see [`geometry_from_setup`]).
#[must_use]
pub fn page_geometry(doc: &Document) -> PageGeometry {
    if let Some(geometry) = doc.page.as_ref().and_then(geometry_from_setup) {
        return geometry;
    }
    let size = US_LETTER;
    PageGeometry {
        size,
        content: Rect {
            x: DEFAULT_MARGIN,
            y: DEFAULT_MARGIN,
            width: size.width - 2.0 * DEFAULT_MARGIN,
            height: size.height - 2.0 * DEFAULT_MARGIN,
        },
    }
}

/// HOOK(font names): the family for a run, from `Document::font_name` (the font table in
/// v4–6, stored names or the classic Mac font numbers in v1–3); serif when unnamed.
#[must_use]
pub fn font_family(doc: &Document, run: &CharRun) -> FontFamily {
    if let Some(name) = doc.font_name(run.font_id) {
        return family_for_font_name(&Encoding::MacRoman.decode(name));
    }
    let classic = matches!(
        doc.header.generation,
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3
    );
    match classic.then(|| classic_font_name(run.font_id)).flatten() {
        Some(name) => family_for_font_name(name),
        None => FontFamily::Serif,
    }
}

/// HOOK(character colours): the run's colour (`CharRun.color`, from the palette); black
/// when the index is outside it.
#[must_use]
pub fn run_color(doc: &Document, run: &CharRun) -> Rgb {
    let _ = doc;
    run.color.map_or(Rgb::BLACK, |c| Rgb {
        red: c.r,
        green: c.g,
        blue: c.b,
    })
}

/// HOOK(rulers): the format of the paragraph starting at byte `start` of `frame`: the ruler
/// of its paragraph run (`TextFrame.paragraphs`), else the default ruler.
#[must_use]
pub fn paragraph_format(doc: &Document, frame: &TextFrame, start: usize) -> ParagraphFormat {
    ruler_at(&doc.rulers, frame, start).map_or_else(ParagraphFormat::default, format_from_ruler)
}

/// HOOK(tokens): the text a control byte at `offset` stands for: footnote marks `[n]`,
/// merge fields `«name»`, and with `pages` (headers and footers) the page number and count.
/// `None` drops the byte (other tokens, control bytes without a token).
#[must_use]
pub fn token_text(
    doc: &Document,
    frame: &TextFrame,
    offset: usize,
    byte: u8,
    encoding: Encoding,
    pages: Option<PageNumbers>,
) -> Option<String> {
    let _ = byte;
    token_string(doc, frame, offset, encoding, pages)
}

/// HOOK(graphics layout): the frames that flow as body text. Today the body frame, or when
/// there is none every text box in file order (drawings, letterheads). Once frames are
/// placed by `placed_items`, return only the body frame here.
#[must_use]
pub fn body_frames(doc: &Document) -> Vec<&TextFrame> {
    if let Some(main) = doc.main_text_frame() {
        return vec![main];
    }
    doc.text_frames
        .iter()
        .filter(|f| matches!(f.position, FramePosition::Frame | FramePosition::Unknown(_)))
        .collect()
}

/// HOOK(graphics layout): whether a picture still flows after the body text because no
/// layout places it. Return `false` for pictures `placed_items` draws.
#[must_use]
pub fn flows_after_body(doc: &Document, picture: &Picture) -> bool {
    let _ = doc;
    picture.kind == PictureKind::Embedded
}

/// HOOK(graphics layout): absolutely placed items (text boxes by zone id, pictures,
/// shapes) with their page. Wire the per-page frame layout here; use
/// [`super::frame_block`] for text frames.
#[must_use]
pub fn placed_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    let _ = (doc, encoding, page, measure);
    Vec::new()
}

/// HOOK(tables): the main table of a spreadsheet or database document (`Document.spreadsheets`,
/// `Document.databases`, zone 1) as `RenderItem::Table`s from page 0 on, continuing down and
/// then across pages. Spreadsheet frames inside other documents wait for the frame layout.
#[must_use]
pub fn table_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    main_table_grid(doc, encoding).map_or_else(Vec::new, |grid| grid_items(&grid, page.content, 0, measure))
}

/// HOOK(bitmaps): a painting document's bitmaps (`Document.bitmaps`, RGBA) as images, one
/// per page, shrunk to the content area. Bitmaps in other documents are paint frames that the
/// graphics layout (`placed_items`) will place; they are skipped here.
#[must_use]
pub fn bitmap_items(doc: &Document, page: &PageGeometry) -> Vec<PlacedItem> {
    painting_items(doc, page.content)
}

/// HOOK(page setup): the boxes header and footer text is laid out in: the lower half of the
/// top margin and the margin below the body, from the page setup's margins. The parsed model
/// stores no header or footer height (`PageSetup` has the zone ids only), so the boxes keep
/// these proportions.
#[must_use]
pub fn header_footer_rects(doc: &Document, page: &PageGeometry) -> (Rect, Rect) {
    let _ = doc;
    let content = page.content;
    let header_top = content.y / 2.0;
    let footer_top = content.bottom() + (page.size.height - content.bottom()) / 4.0;
    let header = Rect {
        y: header_top,
        height: content.y - header_top,
        ..content
    };
    let footer = Rect {
        y: footer_top,
        height: page.size.height - footer_top,
        ..content
    };
    (header, footer)
}

/// HOOK(page setup): the header and footer frames, as the `DocInfo` names them
/// ([`super::page_setup::running_frames`]).
#[must_use]
pub fn header_footer_frames(doc: &Document) -> (Option<&TextFrame>, Option<&TextFrame>) {
    super::page_setup::running_frames(doc)
}
