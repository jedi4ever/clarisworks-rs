//! A clip-art library's contact sheet (ADR 0073): the pages take the sizes
//! [`clarisworks::Document::library_sheet`] gives them (US Letter, or larger for an entry that
//! needs it) and every entry gets its name centred under it. The entries' objects come from
//! [`clarisworks::Document::layout`] like a drawing's.

use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{PageSize, Rect, RenderItem, RenderPage};
use crate::style::{Alignment, FontFamily, Paragraph, ParagraphFormat, Rgb, StyledText, TextStyle};
use clarisworks::{Document, Encoding};

/// Size of the entry names.
const LABEL_SIZE: f32 = 9.0;
/// Grey of the entry names.
const LABEL_GREY: u8 = 0x44;

/// Sets the sheet's page sizes on `pages` (adding pages that hold only names) and adds the
/// names (an unnamed entry gets none).
pub fn finish_library_pages(
    doc: &Document,
    encoding: Encoding,
    pages: &mut [RenderPage],
    measure: &dyn TextMeasure,
) {
    let (Some(sheet), Some(library)) = (doc.library_sheet(), doc.library.as_ref()) else {
        return;
    };
    // `Document::layout` gives a library the sheet's pages, one per sheet page.
    for (page, sheet_page) in pages.iter_mut().zip(&sheet) {
        page.size = PageSize {
            width: sheet_page.width,
            height: sheet_page.height,
        };
        page.clip = None;
        for cell in &sheet_page.cells {
            let Some(entry) = library.entries.get(cell.entry).filter(|e| !e.name.is_empty()) else {
                continue;
            };
            let rect = Rect {
                x: cell.label.left,
                y: cell.label.top,
                width: cell.label.width(),
                height: cell.label.height(),
            };
            let label = label_paragraph(&entry.name_text(encoding));
            page.items
                .push(RenderItem::TextBlock(lay_out_block(rect, &[label], measure)));
        }
    }
}

/// An entry's name as a centred paragraph of small grey sans-serif text.
fn label_paragraph(name: &str) -> Paragraph {
    let style = TextStyle {
        family: FontFamily::Sans,
        size: LABEL_SIZE,
        color: Rgb {
            red: LABEL_GREY,
            green: LABEL_GREY,
            blue: LABEL_GREY,
        },
        ..TextStyle::default()
    };
    Paragraph {
        runs: vec![StyledText::plain(name, style)],
        format: ParagraphFormat {
            alignment: Alignment::Center,
            ..ParagraphFormat::default()
        },
        empty_style: style,
        ..Paragraph::default()
    }
}
