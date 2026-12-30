use super::*;
use crate::model::{PageSize, ShapeItem, TextLine, TextSegment};
use crate::style::TextStyle;

pub(super) fn square(size: f32) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(Rect {
            x: 0.0,
            y: 0.0,
            width: size,
            height: size,
        }),
        fill: None,
        stroke: None,
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

pub(super) fn segment(x: f32, text: &str, inline: Option<InlineRef>) -> TextSegment {
    TextSegment {
        x,
        width: 10.0,
        text: text.into(),
        style: TextStyle::default(),
        inline,
        field: None,
    }
}

pub(super) fn page_with(segments: Vec<TextSegment>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 100.0,
            height: 100.0,
        },
        items: vec![RenderItem::TextBlock(TextBlock {
            rect: Rect::default(),
            lines: vec![TextLine {
                baseline: 50.0,
                segments,
            }],
            rotation: None,
        })],
        clip: None,
    }
}

#[test]
fn lifts_objects_onto_the_baseline() {
    let object = Arc::new(InlineObject {
        width: 20.0,
        height: 20.0,
        items: vec![square(20.0)],
        text_boxes: Vec::new(),
    });
    let mut pages = vec![page_with(vec![
        segment(10.0, "ab", None),
        segment(30.0, "\u{fffc}", Some(object)),
    ])];
    lift_inline_objects(&mut pages, &crate::layout::fake::HalfEm);
    let items = &pages[0].items;
    assert_eq!(items.len(), 2);
    let RenderItem::TextBlock(block) = &items[0] else {
        panic!("text block first")
    };
    assert_eq!(block.lines[0].segments.len(), 1, "object segment removed");
    let RenderItem::Shape(shape) = &items[1] else {
        panic!("lifted shape")
    };
    let ShapeGeometry::Rectangle(rect) = shape.geometry else {
        panic!("rectangle")
    };
    assert_eq!((rect.x, rect.y), (30.0, 30.0));
}

#[test]
fn translates_lines_and_polylines() {
    let line = RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Polyline {
            points: vec![(1.0, 2.0)],
            closed: false,
        },
        fill: None,
        stroke: None,
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    });
    let RenderItem::Shape(moved) = translated(&line, 10.0, 20.0) else {
        panic!("shape")
    };
    assert_eq!(
        moved.geometry,
        ShapeGeometry::Polyline {
            points: vec![(11.0, 22.0)],
            closed: false
        }
    );
}

#[test]
fn turned_blocks_and_images_move_their_centre() {
    let turn = crate::model::Rotation::about(90.0, (5.0, 5.0));
    let block = RenderItem::TextBlock(TextBlock {
        rect: Rect::default(),
        lines: vec![],
        rotation: turn,
    });
    let RenderItem::TextBlock(moved) = translated(&block, 10.0, 20.0) else {
        panic!("block")
    };
    assert_eq!(moved.rotation.map(|t| t.centre), Some((15.0, 25.0)));
    let image = RenderItem::Image(crate::model::ImageItem {
        rect: Rect::default(),
        image: crate::model::RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0; 4],
            jpeg: None,
            pdf: None,
        },
        rotation: turn,
        mirrored: false,
    });
    let RenderItem::Image(moved) = translated(&image, 10.0, 20.0) else {
        panic!("image")
    };
    assert_eq!(moved.rotation.map(|t| t.centre), Some((15.0, 25.0)));
}
