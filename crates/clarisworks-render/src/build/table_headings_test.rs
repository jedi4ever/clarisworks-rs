//! The headings as AppleWorks's PostScript draws them: public `Cashflow Statement`, page 1
//! (text area at 6, 5 in its PostScript coordinates; headings 30 wide and 14 high; column A
//! 220 points, B 66; rows 1 and 2 18 points each).

use super::*;
use crate::model::TextBlock;

fn items() -> Vec<RenderItem> {
    sized(30.0, 14.0)
}

/// The page with headings `width` wide and `height` high (0: that band is hidden).
fn sized(width: f32, height: f32) -> Vec<RenderItem> {
    let frame = SheetFrame {
        heading_height: height,
        heading_width: width,
        ..SheetFrame::default()
    };
    let page = PageCells {
        columns: &[(0, 220.0), (1, 66.0)],
        rows: &[(0, 18.0), (1, 18.0)],
        origin: (6.0, 5.0),
    };
    heading_items(&frame, &page)
}

/// A 1-point line: from, to, grey level.
type Line = ((f32, f32), (f32, f32), u8);

/// Every 1-point line.
fn lines(items: &[RenderItem]) -> Vec<Line> {
    items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(ShapeItem {
                geometry: ShapeGeometry::Line { from, to },
                stroke: Some(colour),
                stroke_width,
                ..
            }) if (*stroke_width - 1.0).abs() < f32::EPSILON => Some((*from, *to, colour.red)),
            _ => None,
        })
        .collect()
}

#[test]
fn lines_sit_where_appleworks_draws_them() {
    let lines = lines(&items());
    for want in [
        ((7.0, 6.5), (36.0, 6.5), 255),     // corner, white top: `29 7 6.5 @c`
        ((36.5, 6.0), (36.5, 20.0), 0),     // corner's black side: `14 36.5 6 @w`
        ((36.0, 19.5), (323.0, 19.5), 0),   // under the column band: `485 36 19.5 @c` (A + B)
        ((37.0, 6.5), (256.0, 6.5), 255),   // column A, white top: `219 37 6.5 @c`
        ((38.0, 18.5), (256.0, 18.5), 136), // column A, grey bottom: `218 38 18.5 @c`
        ((255.5, 7.0), (255.5, 19.0), 136), // column A, grey right: `12 255.5 7 @w`
        ((256.5, 6.0), (256.5, 20.0), 0),   // after column A: `14 256.5 6 @w`
        ((7.0, 6.5), (324.0, 6.5), 0),      // the band's top edge: `515 7 6.5 @c`
        ((8.0, 20.5), (36.0, 20.5), 255),   // row 1, white top: `28 8 20.5 @c`
        ((8.5, 20.0), (8.5, 37.0), 255),    // row 1, white left: `17 8.5 20 @w`
        ((9.0, 36.5), (36.0, 36.5), 136),   // row 1, grey bottom: `27 9 36.5 @c`
        ((8.0, 37.5), (37.0, 37.5), 0),     // under row 1: `29 8 37.5 @c`
        ((7.5, 6.0), (7.5, 57.0), 0),       // the band's left edge: `708 7.5 6 @w` (two rows)
    ] {
        assert!(lines.contains(&want), "{want:?} missing from {lines:?}");
    }
}

#[test]
fn labels_follow_the_cells() {
    let labels: Vec<(String, f32, f32)> = items()
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(TextBlock { lines, .. }) => {
                let segment = &lines[0].segments[0];
                Some((segment.text.clone(), segment.x, lines[0].baseline))
            }
            _ => None,
        })
        .collect();
    let want = [
        ("A", 143.0, 16.0),
        ("B", 287.0, 16.0),
        ("1", 19.0, 34.0),
        ("2", 19.0, 52.0),
    ];
    let want: Vec<(String, f32, f32)> = want.iter().map(|(t, x, y)| ((*t).to_string(), *x, *y)).collect();
    assert_eq!(labels, want);
}

#[test]
fn one_band_alone_draws_its_cells_and_none_of_the_other() {
    let texts = |items: &[RenderItem]| -> Vec<String> {
        items
            .iter()
            .filter_map(|item| match item {
                RenderItem::TextBlock(TextBlock { lines, .. }) => Some(lines[0].segments[0].text.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(texts(&sized(0.0, 14.0)), ["A", "B"]);
    assert_eq!(texts(&sized(30.0, 0.0)), ["1", "2"]);
    assert!(sized(0.0, 0.0).is_empty(), "no headings, no frame");
}
