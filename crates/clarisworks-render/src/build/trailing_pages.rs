//! Pages past AppleWorks's own page count that hold no text are not printed.
//!
//! A word-processing document stores the page grid AppleWorks laid out (`DocInfo` pages
//! across × down, `docs/format/page-setup.md`). Shapes and pictures anchored below its last
//! page are not printed: AppleWorks's prints of 2 private documents stopped at the stored
//! count where page-anchored graphics reached one or two pages further (ADR 0040). Pages
//! with text stay, whatever the count says.

use crate::model::{RenderItem, RenderPage};

/// Drops the trailing pages after the first `stored` that hold no text line.
pub fn drop_textless_pages_past(pages: &mut Vec<RenderPage>, stored: usize) {
    let keep = pages
        .iter()
        .rposition(has_text)
        .map_or(0, |last| last + 1)
        .max(stored)
        .max(1);
    pages.truncate(keep);
}

/// The page count AppleWorks stored for a word-processing document, if any.
#[must_use]
pub fn stored_page_count(doc: &clarisworks::Document) -> Option<usize> {
    if doc.kind() != clarisworks::DocumentKind::WordProcessing {
        return None;
    }
    let page = doc.page.as_ref()?;
    let count = usize::from(page.pages_across?) * usize::from(page.pages_down?);
    (count > 0).then_some(count)
}

fn has_text(page: &RenderPage) -> bool {
    page.items.iter().any(|item| match item {
        RenderItem::TextBlock(block) => block
            .lines
            .iter()
            .any(|line| line.segments.iter().any(|s| !s.text.trim().is_empty())),
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::drop_textless_pages_past;
    use crate::model::{PageSize, Rect, RenderItem, RenderPage, TextBlock, TextLine, TextSegment};
    use crate::style::TextStyle;

    fn page(text: Option<&str>) -> RenderPage {
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let lines = text.map_or_else(Vec::new, |text| {
            vec![TextLine {
                baseline: 5.0,
                segments: vec![TextSegment {
                    x: 0.0,
                    width: 5.0,
                    text: text.into(),
                    style: TextStyle::default(),
                    inline: None,
                    field: None,
                }],
            }]
        });
        RenderPage {
            size: PageSize {
                width: 100.0,
                height: 100.0,
            },
            items: vec![RenderItem::TextBlock(TextBlock {
                rect,
                lines,
                rotation: None,
            })],
            clip: None,
        }
    }

    #[test]
    fn drops_graphics_pages_after_the_stored_count() {
        let mut pages = vec![page(Some("a")), page(Some("b")), page(None), page(Some(" "))];
        drop_textless_pages_past(&mut pages, 2);
        assert_eq!(pages.len(), 2);
    }

    #[test]
    fn keeps_the_stored_count_and_every_page_with_text() {
        let mut pages = vec![page(Some("a")), page(None), page(None)];
        drop_textless_pages_past(&mut pages, 2);
        assert_eq!(pages.len(), 2, "stored count kept even if empty");
        let mut pages = vec![page(Some("a")), page(None), page(Some("c"))];
        drop_textless_pages_past(&mut pages, 1);
        assert_eq!(pages.len(), 3, "text past the count stays");
        let mut empty = vec![page(None), page(None)];
        drop_textless_pages_past(&mut empty, 0);
        assert_eq!(empty.len(), 1);
    }
}
