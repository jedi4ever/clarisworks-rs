//! A printed database page shows only what lies inside the printer's imageable area:
//! AppleWorks clips each page to it (`gS 0 0 552 728 rC` in the PostScript of public
//! `notsort.db`, whose name column starts 21 points left of it and prints cut, and whose
//! header title past the right edge does not print; ADR 0063). Text that crosses a side is
//! cut there; shapes and pictures print whole (no public print needs more).

use crate::model::{Rect, RenderItem, TableItem, TextBlock};

/// `item` cut to `area` when it is text crossing one of its sides.
pub fn clip_to_area(item: RenderItem, area: Rect) -> RenderItem {
    match item {
        RenderItem::TextBlock(block) if block.rotation.is_none() && crosses(&block, area) => {
            RenderItem::Table(TableItem {
                rect: area,
                column_widths: Vec::new(),
                row_heights: Vec::new(),
                cells: vec![block],
                clips: vec![area],
                grid: false,
            })
        }
        RenderItem::Table(mut table) if table.cells.iter().any(|cell| crosses(cell, area)) => {
            for clip in &mut table.clips {
                *clip = intersect(*clip, area);
            }
            RenderItem::Table(table)
        }
        other => other,
    }
}

/// Whether any glyph run of `block` may reach past a side of `area`.
fn crosses(block: &TextBlock, area: Rect) -> bool {
    block.rect.y < area.y
        || block.lines.iter().any(|line| {
            line.baseline > area.y + area.height
                || line
                    .segments
                    .iter()
                    .any(|s| s.x < area.x || s.x + s.width > area.x + area.width)
        })
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let right = (a.x + a.width).min(b.x + b.width);
    let bottom = (a.y + a.height).min(b.y + b.height);
    Rect {
        x,
        y,
        width: (right - x).max(0.0),
        height: (bottom - y).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::clip_to_area;
    use crate::model::{Rect, RenderItem, TextBlock, TextLine, TextSegment};

    const AREA: Rect = Rect {
        x: 30.0,
        y: 31.0,
        width: 552.0,
        height: 728.0,
    };

    fn text_at(x: f32, width: f32) -> RenderItem {
        RenderItem::TextBlock(TextBlock {
            rect: Rect {
                x,
                y: 90.0,
                width,
                height: 15.0,
            },
            lines: vec![TextLine {
                baseline: 100.0,
                segments: vec![TextSegment {
                    x,
                    width,
                    text: "dolphin.mov".into(),
                    style: crate::style::TextStyle::default(),
                    inline: None,
                    field: None,
                }],
            }],
            ..TextBlock::default()
        })
    }

    #[test]
    fn text_inside_the_area_stays_as_it_is() {
        let inside = text_at(40.0, 60.0);
        assert_eq!(clip_to_area(inside.clone(), AREA), inside);
    }

    #[test]
    fn text_crossing_the_left_side_is_cut_there() {
        let RenderItem::Table(table) = clip_to_area(text_at(9.0, 60.0), AREA) else {
            panic!("a clipped block");
        };
        assert_eq!(table.clips, vec![AREA]);
        assert_eq!(table.cells[0].lines[0].segments[0].x, 9.0);
    }
}
