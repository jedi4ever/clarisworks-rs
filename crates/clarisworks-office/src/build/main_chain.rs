//! Word processing whose body AppleWorks saved as a chain of page frames (most public
//! letters and reports: the saved page layout places the main text zone, so the renderer
//! flows it through those frames, `hooks::body_frames` is empty). The DOCX flows that body
//! as ordinary Word paragraphs anyway, so it stays editable and re-flows in Word; the frames'
//! text blocks are taken out of the page-placed objects so the text is not there twice.

use clarisworks::{Document, ObjectKind, TextFrame};
use clarisworks_render::internals::build::{hooks, PlacedItem};
use clarisworks_render::model::{Rect, RenderItem};
use clarisworks_render::style::Paragraph;

/// The main text frame when the layout places it in page frames instead of flowing it, and
/// those frames are an ordinary body: one per page, as wide as the page's text area and
/// starting near its top. Newsletters and forms whose body runs through several frames on a
/// page keep their fixed pages (`pages`).
#[must_use]
pub fn chained_main(doc: &Document) -> Option<&TextFrame> {
    let main = doc.main_text_frame()?;
    if !hooks::body_frames(doc).is_empty() {
        return None;
    }
    let rects = zone_rects(doc, main.zone_id);
    let content = hooks::page_geometry(doc).content;
    let mut pages: Vec<usize> = rects.iter().map(|(page, _)| *page).collect();
    pages.dedup();
    let body_like = |rect: &Rect| {
        (rect.x - content.x).abs() <= 36.0
            && (rect.width - content.width).abs() <= 72.0
            && (rect.y - content.y).abs() <= content.height / 3.0
    };
    (!rects.is_empty() && pages.len() == rects.len() && rects.iter().all(|(_, rect)| body_like(rect)))
        .then_some(main)
}

/// The rectangles (0-based page, bounds) of the frames that show text zone `zone`.
#[must_use]
pub fn zone_rects(doc: &Document, zone: u16) -> Vec<(usize, Rect)> {
    let mut rects = Vec::new();
    for page in doc.layout() {
        for placed in &page.objects {
            if matches!(placed.object.kind, ObjectKind::TextFrame { zone_id, .. } if zone_id == zone) {
                let b = placed.bounds;
                let rect = Rect {
                    x: b.left,
                    y: b.top,
                    width: b.width(),
                    height: b.height(),
                };
                rects.push((usize::from(page.number.saturating_sub(1)), rect));
            }
        }
    }
    rects
}

/// The body's text without white space, to recognise the blocks that show it.
#[must_use]
pub fn squeezed(paragraphs: &[Paragraph]) -> String {
    paragraphs
        .iter()
        .flat_map(|p| &p.runs)
        .flat_map(|r| r.text.chars())
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// Whether `item` is a text block of the body: most of its area inside one of `rects` on
/// the same page, and its text part of the body's (`body`, from [`squeezed`]); a text box
/// drawn over the body frame keeps its place.
#[must_use]
pub fn in_frames(item: &PlacedItem, rects: &[(usize, Rect)], body: &str) -> bool {
    let RenderItem::TextBlock(block) = &item.item else {
        return false;
    };
    let area = (block.rect.width * block.rect.height).max(1e-3);
    let inside = rects
        .iter()
        .filter(|(page, _)| *page == item.page)
        .any(|(_, frame)| overlap(&block.rect, frame) / area > 0.8);
    let text: String = block
        .lines
        .iter()
        .flat_map(|l| &l.segments)
        .flat_map(|s| s.text.chars())
        .filter(|c| !c.is_whitespace())
        .collect();
    inside && body.contains(&text)
}

fn overlap(a: &Rect, b: &Rect) -> f32 {
    let width = (a.right().min(b.right()) - a.x.max(b.x)).max(0.0);
    let height = (a.bottom().min(b.bottom()) - a.y.max(b.y)).max(0.0);
    width * height
}

#[cfg(test)]
mod tests {
    use super::*;
    use clarisworks_render::model::{TextBlock, TextLine, TextSegment};
    use clarisworks_render::style::{StyledText, TextStyle};

    fn block(page: usize, rect: Rect, text: &str) -> PlacedItem {
        let segment = TextSegment {
            x: 0.0,
            width: 0.0,
            text: text.into(),
            style: TextStyle::default(),
            inline: None,
            field: None,
        };
        let line = TextLine {
            segments: vec![segment],
            ..TextLine::default()
        };
        let block = TextBlock {
            rect,
            lines: vec![line],
            ..TextBlock::default()
        };
        PlacedItem {
            page,
            item: RenderItem::TextBlock(block),
        }
    }

    #[test]
    fn blocks_of_the_body_inside_its_frames_are_left_out() {
        let frame = Rect {
            x: 72.0,
            y: 72.0,
            width: 468.0,
            height: 648.0,
        };
        let rects = [(1, frame)];
        let run = StyledText::plain("Dear reader, hello", TextStyle::default());
        let body = squeezed(&[Paragraph {
            runs: vec![run],
            ..Paragraph::default()
        }]);
        let inside = Rect {
            x: 74.0,
            y: 80.0,
            width: 460.0,
            height: 600.0,
        };
        assert!(in_frames(&block(1, inside, "reader, hello"), &rects, &body));
        assert!(
            !in_frames(&block(1, inside, "Company Name"), &rects, &body),
            "a text box over the body"
        );
        assert!(
            !in_frames(&block(0, inside, "hello"), &rects, &body),
            "another page"
        );
        let elsewhere = Rect {
            x: 500.0,
            y: 700.0,
            width: 100.0,
            height: 50.0,
        };
        assert!(
            !in_frames(&block(1, elsewhere, "hello"), &rects, &body),
            "mostly outside"
        );
    }
}
