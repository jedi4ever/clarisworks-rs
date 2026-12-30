//! Gradient fills reach both writers as real gradients.

use clarisworks_render::model::{
    GradientFill, GradientGeometry, PageSize, Rect, RenderItem, RenderPage, ShapeGeometry, ShapeItem,
};
use clarisworks_render::style::Rgb;
use clarisworks_render::{write_html, write_pdf};

const RED: Rgb = Rgb {
    red: 0xdd,
    green: 0,
    blue: 0,
};
const YELLOW: Rgb = Rgb {
    red: 0xff,
    green: 0xff,
    blue: 0,
};

fn page(geometry: GradientGeometry) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Rectangle(Rect {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 200.0,
            }),
            fill: Some(RED),
            stroke: None,
            stroke_width: 0.0,
            gradient: Some(GradientFill {
                geometry,
                stops: vec![(0.0, RED), (1.0, YELLOW)],
            }),
            fill_pattern: None,
            stroke_pattern: None,
            rotation: None,
        })],
        clip: None,
    }
}

fn shading_types(pdf: &[u8]) -> Vec<i64> {
    let doc = lopdf::Document::load_mem(pdf).expect("PDF parses");
    let mut types: Vec<i64> = doc
        .objects
        .values()
        .filter_map(|object| match object {
            lopdf::Object::Dictionary(d) => d.get(b"ShadingType").ok()?.as_i64().ok(),
            lopdf::Object::Stream(s) => s.dict.get(b"ShadingType").ok()?.as_i64().ok(),
            _ => None,
        })
        .collect();
    types.sort_unstable();
    types
}

#[test]
fn linear_and_radial_gradients_become_pdf_shadings() {
    let linear = page(GradientGeometry::Linear {
        from: (60.0, 220.0),
        to: (60.0, 20.0),
    });
    assert_eq!(shading_types(&write_pdf(&[linear]).unwrap()), vec![2]);
    let radial = page(GradientGeometry::Radial {
        centre: (100.0, 30.0),
        radius: 150.0,
    });
    assert_eq!(shading_types(&write_pdf(&[radial]).unwrap()), vec![3]);
}

#[test]
fn html_shapes_reference_an_svg_gradient() {
    let html = write_html(&[page(GradientGeometry::Linear {
        from: (60.0, 220.0),
        to: (60.0, 20.0),
    })]);
    assert!(html.contains("<linearGradient"), "{html}");
    assert!(html.contains("stop-color=\"#ffff00\""));
    assert!(html.contains("fill=\"url(#"));
    let radial = write_html(&[page(GradientGeometry::Radial {
        centre: (100.0, 30.0),
        radius: 150.0,
    })]);
    assert!(radial.contains("<radialGradient"));
}
