//! A sheet cell's text in a floating Word table (`sheet_table`): the columns it covers (its
//! own cell, widened over the empty cells its text runs into, margins included) and the
//! paragraph, aligned as drawn and allowed to run out of the cell rather than wrap where our
//! layout lets it run past its room.

use crate::docx::model::{Para, Piece};
use clarisworks_render::model::{Rect, TableItem, TextBlock};
use clarisworks_render::style::{Alignment, ParagraphFormat};

/// The index of the band (widths or heights from 0) that `offset` falls in.
pub(super) fn slot(sizes: &[f32], offset: f32) -> Option<usize> {
    let mut start = 0.0;
    for (index, size) in sizes.iter().enumerate() {
        if offset < start + size - 0.01 {
            return (offset >= start - 1.0).then_some(index);
        }
        start += size;
    }
    None
}

/// The column of `block`'s own cell (where its text starts, or ends when it is drawn at the
/// right of its room) and the columns its text covers with Word's cell margins, inside
/// `room` (the cells layout let it use; text wider than its room runs out of it).
pub(super) fn text_columns(
    table: &TableItem,
    block: &TextBlock,
    room: &Rect,
) -> Option<(usize, usize, usize)> {
    let (left, right) = text_extent(block)?;
    let columns = &table.column_widths;
    let total: f32 = columns.iter().sum();
    let inside = |x: f32| (x - table.rect.x).clamp(0.0, (total - 0.02).max(0.0));
    let at = |x: f32| slot(columns, inside(x));
    let (low, high) = (left.max(room.x), right.min(room.right()));
    let mut first = at(low + 0.5)?;
    let mut last = at(high - 0.5)?.max(first);
    first = first.min(at((left - CELL_MARGIN).max(room.x) + 0.01)?);
    last = last.max(at((right + CELL_MARGIN).min(room.right()) - 0.01)?);
    let own = if (room.right() - right).abs() < (left - room.x).abs() {
        last.min(at(high - 0.5)?)
    } else {
        first.max(at(low + 0.5)?)
    };
    Some((own, first, last))
}

/// The left and right edge of `block`'s text (`None` without text).
fn text_extent(block: &TextBlock) -> Option<(f32, f32)> {
    let segments = block.lines.iter().flat_map(|l| &l.segments);
    let (left, right) = segments.fold((f32::INFINITY, f32::NEG_INFINITY), |(l, r), s| {
        (l.min(s.x), r.max(s.x + s.width))
    });
    (left <= right).then_some((left, right))
}

/// Word's left and right cell margin in our floating tables (29 twips, `table_xml`).
const CELL_MARGIN: f32 = 1.45;

/// How far (points) past its cell text that does not fit may run before Word wraps it.
const OVERRUN: f32 = 36.0;

/// The overlap of two rectangles (empty when they do not meet).
pub(super) fn meet(a: &Rect, b: &Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    Rect {
        x,
        y,
        width: (a.right().min(b.right()) - x).max(0.0),
        height: (a.bottom().min(b.bottom()) - y).max(0.0),
    }
}

/// A cell's text as one paragraph (lines joined by line breaks), aligned as drawn.
pub(super) fn cell_paragraph(block: &TextBlock, cell: Rect) -> Option<Para> {
    let mut runs = Vec::new();
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    for (index, line) in block.lines.iter().filter(|l| !l.segments.is_empty()).enumerate() {
        for (number, segment) in line.segments.iter().enumerate() {
            let separator = match (index, number) {
                (0, 0) => "",
                (_, 0) => "\n",
                _ => " ",
            };
            runs.push(Piece::Text(format!("{separator}{}", segment.text), segment.style));
            left = left.min(segment.x);
            right = right.max(segment.x + segment.width);
        }
    }
    if runs.is_empty() {
        return None;
    }
    let (gap_left, gap_right) = (left - cell.x, cell.right() - right);
    let alignment = if gap_right < 0.0 && gap_left >= -0.5 {
        Alignment::Left // starts in the cell and runs past its right
    } else if gap_left < 0.0 && gap_right >= -0.5 {
        Alignment::Right
    } else if (gap_left - gap_right).abs() < 2.0 && gap_left > 3.0 {
        Alignment::Center
    } else if gap_right < gap_left {
        Alignment::Right
    } else {
        Alignment::Left
    };
    // Text our layout lets run out of its cells (clipped at the sheet's edge in our PDF) runs
    // out of the Word cell too instead of wrapping onto a line the row's height would hide.
    let spill = |gap: f32| {
        if gap < CELL_MARGIN + 1.0 {
            -(OVERRUN + CELL_MARGIN - gap)
        } else {
            0.0
        }
    };
    let (left_indent, right_indent) = match alignment {
        Alignment::Left => (0.0, spill(gap_right)),
        Alignment::Right => (spill(gap_left), 0.0),
        _ => (spill(gap_left), spill(gap_right)),
    };
    Some(Para {
        format: ParagraphFormat {
            alignment,
            left_indent,
            right_indent,
            ..ParagraphFormat::default()
        },
        runs,
        ..Para::default()
    })
}
