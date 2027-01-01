use super::*;
use clarisworks_render::model::{
    ImageItem, RgbaImage, Rotation, ShapeGeometry, TextBlock, TextLine, TextSegment,
};
use clarisworks_render::style::{Rgb, TextStyle};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn shape(rotation: Option<Rotation>) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect(10.0, 10.0, 20.0, 10.0)),
        fill: Some(Rgb::BLACK),
        stroke: Some(Rgb::BLACK),
        stroke_width: 2.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation,
    })
}

fn text_block(rotation: Option<Rotation>, words: &str) -> RenderItem {
    RenderItem::TextBlock(TextBlock {
        rect: rect(100.0, 100.0, 200.0, 5.0),
        lines: vec![TextLine {
            baseline: 112.0,
            segments: vec![TextSegment {
                x: 100.0,
                width: 30.0,
                text: words.into(),
                style: TextStyle::default(),
                inline: None,
                field: None,
            }],
        }],
        rotation,
    })
}

fn image(mirrored: bool) -> RenderItem {
    RenderItem::Image(ImageItem {
        rect: rect(0.0, 0.0, 4.0, 4.0),
        image: RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 255],
            jpeg: None,
            pdf: None,
        },
        rotation: None,
        mirrored,
    })
}

fn kind(placed: &Placed) -> &'static str {
    match placed {
        Placed::Object(Anchored {
            kind: AnchorKind::TextBox(_),
            ..
        }) => "text box",
        Placed::Object(Anchored {
            kind: AnchorKind::Picture(_),
            ..
        }) => "picture",
        Placed::Object(Anchored {
            kind: AnchorKind::Shape(_),
            ..
        }) => "shape",
        Placed::Table(_) => "table",
    }
}

#[test]
fn every_item_kind_maps_in_order() {
    let turn = Rotation::about(90.0, (20.0, 15.0));
    let items = [
        text_block(None, "Text"),
        text_block(turn, "Turned"),
        text_block(None, "\u{fffc}"),
        image(false),
        image(true),
        shape(None),
        shape(turn),
    ];
    let placed = placed_objects(&items);
    let kinds: Vec<&str> = placed.iter().map(kind).collect();
    assert_eq!(
        kinds,
        ["text box", "picture", "picture", "picture", "shape", "picture"]
    );
    let Placed::Object(text_box) = &placed[0] else {
        panic!()
    };
    assert!(
        text_box.rect.height > 12.0,
        "grown to hold its line: {:?}",
        text_box.rect
    );
    let Placed::Object(turned) = &placed[5] else {
        panic!()
    };
    assert!(
        (turned.rect.width - 16.0).abs() < 0.1 && (turned.rect.height - 26.0).abs() < 0.1,
        "{:?}",
        turned.rect
    );
}
