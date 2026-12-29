//! Extension points where model data from other parser areas plugs into rendering.
//!
//! Each function here is the single place one source of document data enters the
//! renderer. Today they return defaults (US Letter, black text, plain rulers, nothing
//! placed); when the parser gains the data, only the body of the matching function changes.
//! The list with the model fields each one waits for is in `docs/specs/pdf-rendering.md`.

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

/// HOOK(page setup): page size and margins. Wire `Document.page` (`PageSetup` with
/// `width_pt`, `height_pt` and margins) here.
#[must_use]
pub fn page_geometry(doc: &Document) -> PageGeometry {
    let _ = doc;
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

/// HOOK(font names): the family for a run. Wire `Document::font_name(run.font_id)` here;
/// today only ClarisWorks 1–3 (classic Mac font numbers) are named, the rest is serif.
#[must_use]
pub fn font_family(doc: &Document, run: &CharRun) -> FontFamily {
    let classic = matches!(
        doc.header.generation,
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3
    );
    match classic.then(|| classic_font_name(run.font_id)).flatten() {
        Some(name) => family_for_font_name(name),
        None => FontFamily::Serif,
    }
}

/// HOOK(character colours): wire `CharRun.color` here.
#[must_use]
pub fn run_color(doc: &Document, run: &CharRun) -> Rgb {
    let _ = (doc, run);
    Rgb::BLACK
}

/// HOOK(rulers): the format of the paragraph starting at byte `start` of `frame`. Wire
/// `TextFrame.paragraphs` (alignment, indents, spacing, tabs) here.
#[must_use]
pub fn paragraph_format(doc: &Document, frame: &TextFrame, start: usize) -> ParagraphFormat {
    let _ = (doc, frame, start);
    ParagraphFormat::default()
}

/// HOOK(tokens): the text a control byte at `offset` stands for (footnote mark, page
/// number, date, merge field). `None` drops the byte, as plain text does today.
#[must_use]
pub fn token_text(doc: &Document, frame: &TextFrame, offset: usize, byte: u8) -> Option<String> {
    let _ = (doc, frame, offset, byte);
    None
}

/// HOOK(graphics layout): the frames that flow as body text: the body frame; without one,
/// the text boxes `Document::layout()` does not place (drawings place theirs).
#[must_use]
pub fn body_frames(doc: &Document) -> Vec<&TextFrame> {
    if let Some(main) = doc.main_text_frame() {
        return vec![main];
    }
    let placed = super::frames::placed_text_zones(doc);
    doc.text_frames
        .iter()
        .filter(|f| matches!(f.position, FramePosition::Frame | FramePosition::Unknown(_)))
        .filter(|f| !placed.contains(&f.zone_id))
        .collect()
}

/// HOOK(graphics layout): whether a picture still flows after the body text because no
/// layout places it (`false` for pictures `placed_items` draws).
#[must_use]
pub fn flows_after_body(doc: &Document, picture: &Picture) -> bool {
    picture.kind == PictureKind::Embedded
        && !super::frames::placed_picture_offsets(doc).contains(&picture.offset)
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
    let _ = page;
    super::frames::layout_items(doc, encoding, measure)
}

/// HOOK(tables): spreadsheet ranges and database records as `RenderItem::Table`. Wire
/// `Document.spreadsheets` and `Document.databases` here.
#[must_use]
pub fn table_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    let _ = (doc, encoding, page, measure);
    Vec::new()
}

/// HOOK(bitmaps): painting documents as `RenderItem::Image`. Wire `Document.bitmaps` (RGBA).
#[must_use]
pub fn bitmap_items(doc: &Document, page: &PageGeometry) -> Vec<PlacedItem> {
    let _ = (doc, page);
    Vec::new()
}

/// HOOK(page setup): the boxes header and footer text is laid out in. Today the middle of
/// the top and bottom margins; wire the stored header/footer positions here.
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
