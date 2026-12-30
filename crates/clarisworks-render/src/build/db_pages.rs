//! Where a database's layout parts print (ADR 0044): AppleWorks prints the current layout,
//! not a table. Each page gets the header part at the top of the text area and the footer
//! part at its bottom; between them the leading grand summary (first page), then per record
//! its leading sub-summaries when their sort field's value starts a group, the body, and
//! its trailing sub-summaries when the group ends; the trailing grand summary follows the
//! last record. A part goes to the next page when it would cross the footer, but every
//! page holds at least one (public `Making a Presentation`: header, body and footer 3
//! points taller than the page, one record per page). When the header alone does not fit
//! on a page (the stationery's introduction layouts), AppleWorks prints the first page only.

use crate::model::Rect;
use clarisworks::{DatabaseLayout, Document, PartKind};

/// Points a part may overrun the text area and still fit (stored heights are whole points,
/// the text area's edges are not).
const SLACK: f32 = 0.5;

/// One printed copy of a layout part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// The 0-based page.
    pub page: usize,
    /// The part printed (index into `DatabaseLayout::parts`).
    pub part: usize,
    /// Its kind.
    pub kind: PartKind,
    /// Added to a layout y to give the page y.
    pub shift: f32,
    /// The record the part shows (index into `Database::records`), for a body.
    pub record: Option<usize>,
    /// For a summary: the positions (into the printed record list) it sums over.
    pub group: Option<(usize, usize)>,
}

/// The bands that print `records` (in print order) through `layout` in the text area
/// `content`, page by page; `key(field, record)` is the value a sub-summary groups by.
#[must_use]
pub fn layout_bands(
    layout: &DatabaseLayout,
    records: &[usize],
    key: &dyn Fn(u8, usize) -> String,
    content: Rect,
) -> Vec<Band> {
    let mut pager = Pager::new(layout, content);
    if content.y + layout.height_of(PartKind::Header) > pager.bottom {
        return pager.bands; // the first page only
    }
    let parts_of = |kind: PartKind| -> Vec<usize> {
        (0..layout.parts.len())
            .filter(|&i| layout.parts[i].kind == kind)
            .collect()
    };
    let all = Some((0, records.len()));
    for i in parts_of(PartKind::LeadingGrandSummary) {
        pager.place(i, None, all);
    }
    let same = |field: u8, a: usize, b: usize| key(field, records[a]) == key(field, records[b]);
    let count = records.len();
    for (pos, &record) in records.iter().enumerate() {
        for i in parts_of(PartKind::LeadingSubSummary) {
            let field = layout.parts[i].key;
            if pos == 0 || !same(field, pos - 1, pos) {
                let end = (pos..count).find(|&e| !same(field, pos, e)).unwrap_or(count);
                pager.place(i, None, Some((pos, end)));
            }
        }
        for i in parts_of(PartKind::Body) {
            pager.place(i, Some(record), None);
        }
        for i in parts_of(PartKind::TrailingSubSummary) {
            let field = layout.parts[i].key;
            if pos + 1 == count || !same(field, pos, pos + 1) {
                let start = (0..=pos).rev().take_while(|&s| same(field, s, pos)).last();
                pager.place(i, None, Some((start.unwrap_or(pos), pos + 1)));
            }
        }
    }
    for i in parts_of(PartKind::TrailingGrandSummary) {
        pager.place(i, None, all);
    }
    pager.bands
}

/// The text area a layout prints in: the page's, its top-left corner at the stored margins
/// (not widened to the printer's imageable area: public `Cash Receipts` stores a top margin
/// of 0 and AppleWorks prints its introduction from the paper's top, losing the title
/// above the imageable area), or at the margins the `DocHeader` stores a second time when
/// those are larger (public `Clients Horizons d'Aventures`: 36/32 then 43/43, one record
/// per page). The bottom stays the page's.
pub fn layout_area(doc: &Document, content: Rect) -> Rect {
    let Some(setup) = doc.page.as_ref() else {
        return content;
    };
    let (again_top, again_left) = setup.margins_again.unwrap_or((0.0, 0.0));
    let (x, y) = (
        setup.margins.left.max(again_left),
        setup.margins.top.max(again_top),
    );
    Rect {
        x,
        y,
        width: content.x + content.width - x,
        height: content.y + content.height - y,
    }
}

/// Puts parts on pages top to bottom.
struct Pager<'a> {
    layout: &'a DatabaseLayout,
    content: Rect,
    /// Where the footer starts (parts may not cross it).
    bottom: f32,
    bands: Vec<Band>,
    page: usize,
    y: f32,
    on_page: usize,
}

impl<'a> Pager<'a> {
    fn new(layout: &'a DatabaseLayout, content: Rect) -> Self {
        let footer = layout.height_of(PartKind::Footer);
        let mut pager = Pager {
            layout,
            content,
            bottom: content.y + content.height - footer + SLACK,
            bands: Vec::new(),
            page: 0,
            y: content.y,
            on_page: 0,
        };
        pager.start_page();
        pager
    }

    fn band(&self, part: usize, at: f32, record: Option<usize>, group: Option<(usize, usize)>) -> Band {
        let top: f32 = self.layout.parts[..part]
            .iter()
            .map(|p| f32::from(p.height))
            .sum();
        Band {
            page: self.page,
            part,
            kind: self.layout.parts[part].kind,
            shift: at - top,
            record,
            group,
        }
    }

    /// The header and footer of the current page; what follows starts under the header.
    fn start_page(&mut self) {
        self.y = self.content.y;
        for part in 0..self.layout.parts.len() {
            let height = f32::from(self.layout.parts[part].height);
            let at = match self.layout.parts[part].kind {
                PartKind::Header => {
                    self.y += height;
                    self.content.y
                }
                PartKind::Footer => self.content.y + self.content.height - height,
                _ => continue,
            };
            self.bands.push(self.band(part, at, None, None));
        }
        self.on_page = 0;
    }

    fn place(&mut self, part: usize, record: Option<usize>, group: Option<(usize, usize)>) {
        let height = f32::from(self.layout.parts[part].height);
        if height <= 0.0 {
            return;
        }
        if self.y + height > self.bottom && self.on_page > 0 {
            self.page += 1;
            self.start_page();
        }
        self.bands.push(self.band(part, self.y, record, group));
        self.y += height;
        self.on_page += 1;
    }
}

#[cfg(test)]
#[path = "db_pages_test.rs"]
mod tests;
