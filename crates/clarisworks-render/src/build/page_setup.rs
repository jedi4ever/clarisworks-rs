//! The page geometry a stored page setup describes, when it is sane.
//!
//! Margins are the stored ones (`docs/format/page-setup.md`), widened where they would put
//! text outside the printer's imageable area from the print record: ClarisWorks never prints
//! there. Several corpus files store zero margins (landscape and reduced pages, e.g.
//! teacurran `alice_landscape`, `alice_50%`) while their print record keeps 18–40 pt clear.
//! The output page is the print record's paper (`PageSetup::paper_size`, ADR 0039): the
//! layout keeps the `DocHeader` size and margins and sits at the paper's top-left corner.

use super::hooks::PageGeometry;
use crate::model::{PageSize, Rect};
use clarisworks::{Document, FramePosition, Margins, PageSetup, PrintRecord, TextFrame};

/// The largest page side a PDF reader must accept (ISO 32000-1, annex C: 14 400 units).
const MAX_SIDE: f32 = 14_400.0;
/// The body must keep at least this much room inside the margins.
const MIN_CONTENT: f32 = 36.0;
/// How far the print record's paper may differ from the page size and still describe it.
const PAPER_TOLERANCE: f32 = 2.0;

/// Page size and content area from `setup`; `None` when a size is not positive (or too
/// large for PDF), a margin is negative, or the margins leave less than half an inch.
#[must_use]
pub fn geometry_from_setup(setup: &PageSetup) -> Option<PageGeometry> {
    let (width, height) = (setup.width_pt, setup.height_pt);
    let side_ok = |v: f32| v.is_finite() && v > 0.0 && v <= MAX_SIDE;
    let margin_ok = |v: f32| v.is_finite() && v >= 0.0;
    let stored = setup.margins;
    if !side_ok(width)
        || !side_ok(height)
        || ![stored.top, stored.left, stored.bottom, stored.right]
            .into_iter()
            .all(margin_ok)
    {
        return None;
    }
    let m = match setup
        .print
        .as_ref()
        .and_then(|p| printable_insets(p, width, height))
    {
        Some(inset) => Margins {
            top: stored.top.max(inset.top),
            left: stored.left.max(inset.left),
            bottom: stored.bottom.max(inset.bottom),
            right: stored.right.max(inset.right),
        },
        None => stored,
    };
    let content = Rect {
        x: m.left,
        y: m.top,
        width: width - m.left - m.right,
        height: height - m.top - m.bottom,
    };
    let (paper_width, paper_height) = setup.paper_size();
    (content.width >= MIN_CONTENT && content.height >= MIN_CONTENT).then_some(PageGeometry {
        size: PageSize { width, height },
        paper: PageSize {
            width: paper_width,
            height: paper_height,
        },
        content,
    })
}

/// The paper edges the printer cannot reach, in points, when the record's paper is this
/// page (within [`PAPER_TOLERANCE`]) and its imageable area lies inside the paper.
fn printable_insets(print: &PrintRecord, width: f32, height: f32) -> Option<Margins> {
    let (h_dpi, v_dpi) = (f32::from(print.horizontal_dpi), f32::from(print.vertical_dpi));
    insets_at(print, width, height, h_dpi, v_dpi)
}

/// The printer's imageable area on the page, which AppleWorks clips a printed database page
/// to (ADR 0063). A record with one resolution 0 (three public databases: 0 vertical, 72
/// horizontal) uses the other here; their page breaks follow the stored margins as before
/// (public `notsort.db` prints 27 records a page, as many as fit without the insets).
#[must_use]
pub fn imageable_area(setup: &PageSetup) -> Option<Rect> {
    let print = setup.print.as_ref()?;
    let (h, v) = (print.horizontal_dpi, print.vertical_dpi);
    let dpi = |a: i16, b: i16| f32::from(if a > 0 { a } else { b });
    let (width, height) = (setup.width_pt, setup.height_pt);
    let inset = insets_at(print, width, height, dpi(h, v), dpi(v, h))?;
    Some(Rect {
        x: inset.left,
        y: inset.top,
        width: width - inset.left - inset.right,
        height: height - inset.top - inset.bottom,
    })
}

fn insets_at(print: &PrintRecord, width: f32, height: f32, h_dpi: f32, v_dpi: f32) -> Option<Margins> {
    if h_dpi <= 0.0 || v_dpi <= 0.0 {
        return None;
    }
    let (paper, page) = (print.paper, print.page);
    let x = |v: i16| f32::from(v) * 72.0 / h_dpi;
    let y = |v: i16| f32::from(v) * 72.0 / v_dpi;
    let same_paper = (x(paper.right) - x(paper.left) - width).abs() <= PAPER_TOLERANCE
        && (y(paper.bottom) - y(paper.top) - height).abs() <= PAPER_TOLERANCE;
    let inset = Margins {
        top: y(page.top) - y(paper.top),
        left: x(page.left) - x(paper.left),
        bottom: y(paper.bottom) - y(page.bottom),
        right: x(paper.right) - x(page.right),
    };
    let inside = [inset.top, inset.left, inset.bottom, inset.right]
        .into_iter()
        .all(|v| v >= 0.0)
        && inset.left + inset.right < width
        && inset.top + inset.bottom < height;
    (same_paper && inside).then_some(inset)
}

/// The header and footer frames: those the `DocInfo` names (`PageSetup.header_zone`,
/// `footer_zone`) when it was read; without it, the first frame of each position.
#[must_use]
pub fn running_frames(doc: &Document) -> (Option<&TextFrame>, Option<&TextFrame>) {
    let find = |position: FramePosition, zone: Option<Option<u16>>| {
        doc.text_frames
            .iter()
            .find(|f| f.position == position && zone.is_none_or(|zone| zone == Some(f.zone_id)))
    };
    // `pages_across` is only set when the DocInfo validated (`style/page_setup.rs`).
    let info = doc.page.as_ref().filter(|p| p.pages_across.is_some());
    (
        find(FramePosition::Header, info.map(|p| p.header_zone)),
        find(FramePosition::Footer, info.map(|p| p.footer_zone)),
    )
}

#[cfg(test)]
mod tests {
    use super::{imageable_area, printable_insets};
    use clarisworks::{Frame, Margins, PageSetup, PrintRecord};

    #[test]
    fn the_imageable_area_of_a_record_without_a_vertical_resolution_uses_the_horizontal_one() {
        // Public `notsort.db`: 0 and 72 dpi, a LaserWriter page 30 and 31 points in; AppleWorks
        // clips its pages there (the page breaks keep the stored margins).
        let print = PrintRecord {
            vertical_dpi: 0,
            horizontal_dpi: 72,
            page: Frame {
                top: 0,
                left: 0,
                bottom: 730,
                right: 552,
            },
            paper: Frame {
                top: -31,
                left: -30,
                bottom: 761,
                right: 582,
            },
            sheet: None,
        };
        assert!(printable_insets(&print, 612.0, 792.0).is_none());
        let setup = PageSetup {
            width_pt: 612.0,
            height_pt: 792.0,
            margins: Margins {
                top: 0.0,
                left: 0.0,
                bottom: 0.0,
                right: 0.0,
            },
            header_zone: None,
            footer_zone: None,
            pages_across: None,
            pages_down: None,
            print: Some(print),
            margins_again: None,
            date_format: None,
            first_page_number: None,
        };
        let area = imageable_area(&setup).expect("an area");
        assert_eq!(
            (area.x, area.y, area.width, area.height),
            (30.0, 31.0, 552.0, 730.0)
        );
    }
}
