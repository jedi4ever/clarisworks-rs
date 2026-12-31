//! Extension points where model data from other parser areas plugs into rendering.
//!
//! Each function here is the single place one source of document data enters the
//! renderer. Today they return defaults (US Letter, black text, plain rulers, nothing
//! placed); when the parser gains the data, only the body of the matching function changes.
//! The list with the model fields each one waits for is in `docs/specs/pdf-rendering.md`.

use super::bitmaps::painting_items;
use super::page_setup::geometry_from_setup;
use super::ruler_format::{format_from_ruler, ruler_at};
use super::tokens::token_string;
pub use super::tokens::PageNumbers;
use super::PlacedItem;
use crate::fonts::family_for_font_name;
use crate::layout::TextMeasure;
use crate::model::{PageSize, Rect};
use crate::style::{FontFamily, ParagraphFormat, Rgb};
use clarisworks::{CharRun, Document, Encoding, FramePosition, Picture, PictureKind, TextFrame};

/// Page size and the body's content area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    /// The page the layout uses (the `DocHeader` size).
    pub size: PageSize,
    /// The sheet the page is printed on (the print record's paper, `PageSetup::paper_size`);
    /// the layout sits at its top-left corner.
    pub paper: PageSize,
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
        paper: size,
        content: Rect {
            x: DEFAULT_MARGIN,
            y: DEFAULT_MARGIN,
            width: size.width - 2.0 * DEFAULT_MARGIN,
            height: size.height - 2.0 * DEFAULT_MARGIN,
        },
    }
}

/// HOOK(font names): the family for a run, from the font table (`run_font_name`); serif when unnamed.
#[must_use]
pub fn font_family(doc: &Document, run: &CharRun) -> FontFamily {
    super::run_font::run_font_name(doc, run).map_or(FontFamily::Serif, |name| family_for_font_name(&name))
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
/// merge fields `«name»`, with `pages` (headers, footers) page number and count, date/time.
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
    let dates = doc.page.as_ref().and_then(|page| page.date_format);
    token_string(doc, frame, offset, encoding, pages).or_else(|| super::field_clock::field_text(byte, dates))
}

/// HOOK(graphics layout): the frames that flow as body text: the body frame unless
/// `Document::layout()` shows it in frames (AppleWorks 6 columns); without a body, the
/// text boxes the layout does not place (drawings place theirs); none for a presentation.
#[must_use]
pub fn body_frames(doc: &Document) -> Vec<&TextFrame> {
    let placed = super::frames::placed_text_zones(doc);
    if let Some(main) = doc.main_text_frame() {
        return if placed.contains(&main.zone_id) {
            Vec::new()
        } else {
            vec![main]
        };
    }
    doc.text_frames
        .iter()
        .filter(|f| matches!(f.position, FramePosition::Frame | FramePosition::Unknown(_)))
        .filter(|f| !placed.contains(&f.zone_id) && doc.presentation.is_none())
        .collect()
}

/// HOOK(graphics layout): whether a picture still flows after the body text because no
/// layout places it (`false` for pictures `placed_items` draws or an inline token shows).
#[must_use]
pub fn flows_after_body(doc: &Document, picture: &Picture) -> bool {
    picture.kind == PictureKind::Embedded
        && doc.presentation.is_none()
        && super::db_items::printed_layout(doc).is_none() // a database prints its layout only
        && !super::frames::placed_picture_offsets(doc).contains(&picture.offset)
        && !super::inline_objects::inline_picture_offsets(doc).contains(&picture.offset)
}

/// HOOK(graphics layout): absolutely placed items from `Document::layout()` (shapes, text
/// boxes by zone id, pictures, painting frames) with their page, back to front. They are
/// drawn before the body text, so page-anchored shapes sit behind it.
#[must_use]
pub fn placed_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    super::frames::layout_items(doc, encoding, page.content, measure)
}

/// HOOK(tables): the main table of a spreadsheet or database document (`Document.spreadsheets`,
/// `Document.databases`, zone 1) as `RenderItem::Table`s from page 0 on. A spreadsheet with
/// saved print settings prints its range across then down, with the drawn objects
/// (`placed`, taken out of it) after the cells of the page that shows their place
/// (`sheet_objects`); other tables go down then across. Spreadsheet frames inside other
/// documents are drawn with the other placed objects (`sheet_frame`, ADR 0045). A
/// database with layouts prints them (`db_items`).
#[must_use]
pub fn table_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
    placed: &mut Vec<PlacedItem>,
) -> Vec<PlacedItem> {
    super::sheet_objects::table_with_objects(doc, encoding, page, measure, placed)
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
/// these proportions. A drawing's header and footer go into the frames stored for them
/// (`drawing_running`, ADR 0041).
#[must_use]
pub fn header_footer_rects(doc: &Document, page: &PageGeometry) -> (Rect, Rect) {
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
    let (stored_header, stored_footer) = super::drawing_running::drawing_running_rects(doc);
    (stored_header.unwrap_or(header), stored_footer.unwrap_or(footer))
}

/// HOOK(page setup): the header and footer frames, as the `DocInfo` names them
/// (`page_setup::running_frames`).
#[must_use]
pub fn header_footer_frames(doc: &Document) -> (Option<&TextFrame>, Option<&TextFrame>) {
    super::page_setup::running_frames(doc)
}
