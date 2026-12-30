//! Tests of `inline_object.rs`: tables and turned shapes moved with their object, and the
//! empty segment an object that carries a link leaves behind.

use super::tests::{page_with, segment, square};
use super::*;

#[test]
fn tables_and_turned_shapes_move_with_their_object() {
    let cell = TextBlock {
        rect: Rect::default(),
        lines: vec![],
        rotation: None,
    };
    let table = RenderItem::Table(crate::model::TableItem {
        rect: Rect {
            x: 1.0,
            y: 2.0,
            width: 30.0,
            height: 10.0,
        },
        column_widths: vec![30.0],
        row_heights: vec![10.0],
        cells: vec![cell],
        clips: vec![Rect {
            x: 1.0,
            y: 2.0,
            width: 30.0,
            height: 10.0,
        }],
        grid: true,
    });
    let RenderItem::Table(moved) = translated(&table, 10.0, 20.0) else {
        unreachable!("a table stays a table")
    };
    assert_eq!((moved.rect.x, moved.rect.y), (11.0, 22.0));
    assert_eq!((moved.clips[0].x, moved.clips[0].y), (11.0, 22.0));
    assert_eq!(moved.cells[0].rect.x, 10.0);
    let RenderItem::Shape(mut shape) = square(4.0) else {
        unreachable!("square is a shape")
    };
    shape.rotation = crate::model::Rotation::about(45.0, (2.0, 2.0));
    let RenderItem::Shape(moved) = translated(&RenderItem::Shape(shape), 10.0, 20.0) else {
        unreachable!("a shape stays a shape")
    };
    assert_eq!(moved.rotation.map(|t| t.centre), Some((12.0, 22.0)));
}

#[test]
fn an_object_that_carries_a_link_leaves_an_empty_segment_for_it() {
    let object = Arc::new(InlineObject {
        width: 20.0,
        height: 20.0,
        items: vec![square(20.0)],
        text_boxes: Vec::new(),
    });
    let mut linked = segment(30.0, "\u{3}", Some(object.clone()));
    linked.style.link = Some(0);
    let mut pages = vec![page_with(vec![linked, segment(60.0, "\u{3}", Some(object))])];
    lift_inline_objects(&mut pages, &crate::layout::fake::HalfEm);
    let RenderItem::TextBlock(block) = &pages[0].items[0] else {
        unreachable!("the text block comes first")
    };
    let kept: Vec<(f32, &str, bool)> = block.lines[0]
        .segments
        .iter()
        .map(|s| (s.x, s.text.as_str(), s.inline.is_some()))
        .collect();
    assert_eq!(
        kept,
        [(30.0, "", false)],
        "the linked one stays, emptied; the other goes"
    );
}
