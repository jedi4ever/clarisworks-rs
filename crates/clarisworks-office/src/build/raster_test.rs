use super::*;
use clarisworks_render::model::{ImageItem, ShapeGeometry, ShapeItem};
use clarisworks_render::style::Rgb;
use std::sync::Arc;

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn filled(geometry: ShapeGeometry) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry,
        fill: Some(Rgb {
            red: 255,
            green: 0,
            blue: 0,
        }),
        stroke: None,
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

fn image(width: u32, height: u32) -> RgbaImage {
    RgbaImage {
        width,
        height,
        pixels: vec![255; (width * height * 4) as usize],
        jpeg: None,
        pdf: None,
    }
}

#[test]
fn a_shape_becomes_a_png_of_its_box() {
    let items = [filled(ShapeGeometry::Oval(rect(100.0, 100.0, 20.0, 10.0)))];
    let picture = raster_picture(&items, rect(100.0, 100.0, 20.0, 10.0)).unwrap();
    assert!(picture.bytes.starts_with(b"\x89PNG") && !picture.jpeg);
    assert!((picture.width - 20.0).abs() < 1e-3 && (picture.height - 10.0).abs() < 1e-3);
    assert!(raster_picture(&items, rect(0.0, 0.0, 0.1, 5.0)).is_none());
}

#[test]
fn jpeg_pictures_keep_their_stream_and_pixels_become_png() {
    let mut photo = image(2, 2);
    photo.jpeg = Some(Arc::new(vec![0xff, 0xd8, 0xff]));
    let picture = picture_of(&photo, 4.0, 4.0).unwrap();
    assert!(picture.jpeg && picture.bytes == [0xff, 0xd8, 0xff]);
    let picture = picture_of(&image(2, 2), 4.0, 4.0).unwrap();
    assert!(picture.bytes.starts_with(b"\x89PNG"));
    let mut broken = image(1, 1);
    broken.pdf = Some(Arc::new(b"not a pdf".to_vec()));
    assert!(picture_of(&broken, 1.0, 1.0).is_none());
}

#[test]
fn the_box_of_items_covers_every_kind() {
    let items = [
        filled(ShapeGeometry::Line {
            from: (10.0, 50.0),
            to: (30.0, 20.0),
        }),
        filled(ShapeGeometry::Polyline {
            points: vec![(5.0, 5.0), (8.0, 9.0)],
            closed: false,
        }),
        RenderItem::Image(ImageItem {
            rect: rect(40.0, 40.0, 10.0, 10.0),
            image: image(1, 1),
            rotation: None,
            mirrored: false,
        }),
    ];
    assert_eq!(item_rect(&items[0]), rect(10.0, 20.0, 20.0, 30.0));
    assert_eq!(item_rect(&items[1]), rect(5.0, 5.0, 3.0, 4.0));
    assert_eq!(item_rect(&items[2]), rect(40.0, 40.0, 10.0, 10.0));
    let empty = filled(ShapeGeometry::Polyline {
        points: Vec::new(),
        closed: true,
    });
    assert_eq!(item_rect(&empty), Rect::default());
}
