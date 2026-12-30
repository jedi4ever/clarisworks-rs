//! Spreadsheet frames inside other documents (drawings, word processing, other sheets): the
//! cells the frame shows, from A1, cut at the frame's edges.
//!
//! Emulator prints of the public stationery (`Car For Sale Sign`, `Business Plan`): AppleWorks
//! draws the frame's cells from its top-left corner in their stored column widths and row
//! heights, with the sheet's own cell styles, number formats, borders and (when the sheet
//! shows it) cell grid, clipped to the frame; text sits on the row's bottom as in a printed
//! sheet (ADR 0042). A frame starts at A1; when several frames show one sheet, each goes on
//! below the rows the one before it showed (public `Olympic Project`: the medal table's
//! second frame starts at row 29, the first row its first frame no longer holds). The frame
//! records store no scroll position (they differ only in their bounds and one flag word).

use super::frame_items::{frame_rectangle, shows_sheet, FramePaint};
use super::shapes::bounds_rect;
use super::sheet_print_grid::{row_height, SheetFrame, HEADING_HEIGHT, HEADING_WIDTH};
use super::table_fills::add_fills;
use super::table_grid::{sheet_rows, Grid, GridCell};
use super::table_layout::grid_layout;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem};
use clarisworks::{Document, Encoding, ObjectKind, PlacedObject, Spreadsheet};

/// Most rows a frame lays out (rows of height 0 would otherwise never fill it).
const MAX_ROWS: usize = 4096;

/// The cells of the spreadsheet a frame object shows, laid out in its rectangle; empty for
/// other objects and for the document's own sheet (printed as the document's table).
#[must_use]
pub fn sheet_frame_items(
    doc: &Document,
    placed: &PlacedObject,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Vec<RenderItem> {
    let ObjectKind::Zone { zone_id, .. } = placed.object.kind else {
        return Vec::new();
    };
    if !shows_sheet(doc, placed) {
        return Vec::new();
    }
    let Some(sheet) = doc.spreadsheets.iter().find(|sheet| sheet.zone_id == zone_id) else {
        return Vec::new();
    };
    let rect = bounds_rect(placed);
    let first_row = first_row(doc, sheet, placed);
    let Some(grid) = frame_grid(doc, sheet, encoding, rect, first_row) else {
        return Vec::new();
    };
    // A little more room than the frame: the cut rows already fit it exactly, and a printed
    // sheet keeps a few points free under its last row.
    let area = Rect {
        height: rect.height + 4.0,
        width: rect.width + 1.0,
        ..rect
    };
    let (items, _) = grid_layout(&grid, area, 0, measure);
    let mut items: Vec<RenderItem> = items
        .into_iter()
        .filter(|p| p.page == 0)
        .map(|p| p.item)
        .collect();
    // AppleWorks strokes the frame's border over the cells.
    items.extend(frame_rectangle(doc, placed, FramePaint::Border));
    items
}

/// The part of `sheet` a frame of `rect`'s size shows: from A1, the columns and rows that
/// start inside it, the last of each cut to the frame's edge.
fn frame_grid(
    doc: &Document,
    sheet: &Spreadsheet,
    encoding: Encoding,
    rect: Rect,
    first_row: usize,
) -> Option<Grid> {
    let print = sheet.print;
    let shown = |flag: bool, stored: u16, default: f32| match (flag, stored) {
        (false, _) => 0.0,
        (true, 0) => default,
        (true, stored) => f32::from(stored),
    };
    let heading_height = print.map_or(0.0, |p| {
        shown(p.column_headings, p.heading_height, HEADING_HEIGHT)
    });
    let heading_width = print.map_or(0.0, |p| shown(p.row_headings, p.heading_width, HEADING_WIDTH));
    let index = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
    let column_widths = cut_to(rect.width - heading_width, 256, &|c| sheet.column_width(index(c)));
    let default_height = print.map_or(0, |p| p.default_row_height);
    let row_heights = cut_to(rect.height - heading_height, MAX_ROWS, &|r| {
        row_height(sheet, default_height, first_row + r)
    });
    if column_widths.is_empty() || row_heights.is_empty() {
        return None;
    }
    let mut rows = sheet_rows(doc, sheet, encoding);
    add_fills(doc, sheet, &mut rows);
    rows.resize(first_row + row_heights.len(), Vec::new());
    let mut rows: Vec<Vec<GridCell>> = rows.drain(first_row..).collect();
    for row in &mut rows {
        row.resize(column_widths.len(), GridCell::default());
    }
    Some(Grid {
        rows,
        header_rows: 0,
        column_widths,
        row_heights,
        print: Some(SheetFrame {
            first_row,
            first_column: 0,
            heading_height,
            heading_width,
            cell_grid: print.is_some_and(|p| p.grid),
        }),
        page_breaks: Vec::new(),
    })
}

/// The sheet row `placed` starts at: 0 for the first frame showing `sheet`, else the row
/// after the last one the frames before it (in drawing order) hold whole.
fn first_row(doc: &Document, sheet: &Spreadsheet, placed: &PlacedObject) -> usize {
    let default_height = sheet.print.map_or(0, |p| p.default_row_height);
    let mut row = 0;
    for other in doc.layout().iter().flat_map(|page| &page.objects) {
        if other.object.offset == placed.object.offset {
            break;
        }
        if !matches!(other.object.kind, ObjectKind::Zone { zone_id, .. } if zone_id == sheet.zone_id) {
            continue;
        }
        let mut room = other.bounds.height() + 0.5;
        while row < MAX_ROWS && row_height(sheet, default_height, row) <= room {
            room -= row_height(sheet, default_height, row);
            row += 1;
        }
    }
    row
}

/// Sizes from index 0 (at most `limit`) of the items that start within `room`, the last one
/// cut to end at `room`.
fn cut_to(room: f32, limit: usize, size: &dyn Fn(usize) -> f32) -> Vec<f32> {
    let mut sizes = Vec::new();
    let mut used = 0.0;
    while sizes.len() < limit && used < room - 0.5 {
        let next = size(sizes.len()).max(0.0);
        // Frames store fractional corners (647.98 for 648 points of columns): within a
        // point the cell is whole.
        sizes.push(if used + next <= room + 1.0 {
            next
        } else {
            room - used
        });
        used += next;
    }
    sizes
}

#[cfg(test)]
mod tests {
    use super::cut_to;

    #[test]
    fn sizes_stop_at_the_room_and_the_last_is_cut() {
        assert_eq!(cut_to(100.0, 10, &|_| 30.0), [30.0, 30.0, 30.0, 10.0]);
        assert_eq!(cut_to(60.0, 10, &|_| 30.0), [30.0, 30.0]);
        assert_eq!(cut_to(59.6, 10, &|_| 30.0), [30.0, 30.0]);
        assert_eq!(cut_to(100.0, 2, &|_| 0.0), [0.0, 0.0]);
        assert_eq!(cut_to(0.0, 10, &|_| 30.0), Vec::<f32>::new());
    }
}
