use super::*;
use crate::docx::model::{ShapeSpec, TextBoxSpec};
use clarisworks_render::model::{Rect, ShapeGeometry};
use clarisworks_render::style::Rgb;

const GREY: Rgb = Rgb {
    red: 221,
    green: 221,
    blue: 221,
};

fn written(object: &Anchored) -> (String, PartContext) {
    let mut xml = Xml::fragment();
    let mut context = PartContext::new(Vec::new(), 1);
    anchored(&mut xml, object, &mut context);
    (xml.finish(), context)
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

#[test]
fn an_anchored_picture_sits_at_its_page_offset() {
    let picture = Picture {
        bytes: vec![9; 4],
        jpeg: false,
        width: 100.0,
        height: 50.0,
    };
    let object = Anchored {
        rect: rect(300.0, 500.0, 100.0, 50.0),
        behind: true,
        kind: AnchorKind::Picture(picture),
    };
    let (xml, context) = written(&object);
    assert!(
        xml.contains("<wp:positionH relativeFrom=\"page\"><wp:posOffset>3810000</wp:posOffset>"),
        "{xml}"
    );
    assert!(
        xml.contains("<wp:positionV relativeFrom=\"page\"><wp:posOffset>6350000</wp:posOffset>"),
        "{xml}"
    );
    assert!(xml.contains("<wp:extent cx=\"1270000\" cy=\"635000\"/>"), "{xml}");
    assert!(
        xml.contains("behindDoc=\"1\"") && xml.contains("<wp:wrapNone/>"),
        "{xml}"
    );
    assert!(
        xml.contains("r:embed=\"rId1\"") && !xml.contains("mc:AlternateContent"),
        "{xml}"
    );
    assert_eq!(context.media.len(), 1);
}

#[test]
fn a_text_box_over_a_shape() {
    let shape = Anchored {
        rect: rect(180.0, 280.0, 240.0, 140.0),
        behind: false,
        kind: AnchorKind::Shape(ShapeSpec {
            geometry: ShapeGeometry::Rectangle(rect(180.0, 280.0, 240.0, 140.0)),
            fill: Some(GREY),
            line: Some((Rgb::BLACK, 1.0)),
        }),
    };
    let (xml, _) = written(&shape);
    assert!(xml.contains("<mc:Choice Requires=\"wps\">"), "{xml}");
    assert!(xml.contains("<a:prstGeom prst=\"rect\">"), "{xml}");
    assert!(
        xml.contains("<a:srgbClr val=\"DDDDDD\"/>") && xml.contains("<a:ln w=\"12700\">"),
        "{xml}"
    );
    let text_box = Anchored {
        rect: rect(200.0, 300.0, 200.0, 100.0),
        behind: false,
        kind: AnchorKind::TextBox(TextBoxSpec::default()),
    };
    let (xml, _) = written(&text_box);
    assert!(xml.contains("<wps:cNvSpPr txBox=\"1\"/>"), "{xml}");
    assert!(xml.contains("<w:txbxContent><w:p/></w:txbxContent>"), "{xml}");
    assert!(
        xml.contains("lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\""),
        "{xml}"
    );
    assert!(
        xml.contains("<a:ln><a:noFill/></a:ln>") && xml.contains("<a:noFill/>"),
        "{xml}"
    );
}

#[test]
fn ovals_round_rectangles_lines_and_polygons() {
    let cases = [
        (
            ShapeGeometry::Oval(rect(0.0, 0.0, 10.0, 10.0)),
            "prst=\"ellipse\"",
        ),
        (
            ShapeGeometry::RoundRect {
                rect: rect(0.0, 0.0, 40.0, 20.0),
                radius: 5.0,
            },
            "fmla=\"val 25000\"",
        ),
        (
            ShapeGeometry::Line {
                from: (40.0, 0.0),
                to: (0.0, 20.0),
            },
            "<a:xfrm flipH=\"1\">",
        ),
        (
            ShapeGeometry::Polyline {
                points: vec![(0.0, 0.0), (40.0, 0.0), (20.0, 20.0)],
                closed: true,
            },
            "<a:lnTo><a:pt x=\"508000\" y=\"0\"/></a:lnTo>",
        ),
    ];
    for (geometry, expected) in cases {
        let object = Anchored {
            rect: rect(0.0, 0.0, 40.0, 20.0),
            behind: false,
            kind: AnchorKind::Shape(ShapeSpec {
                geometry,
                fill: Some(GREY),
                line: None,
            }),
        };
        let (xml, _) = written(&object);
        assert!(xml.contains(expected), "{expected} missing in {xml}");
    }
}

#[test]
fn an_inline_picture_is_a_run_with_its_extent() {
    let mut xml = Xml::fragment();
    let mut context = PartContext::new(Vec::new(), 7);
    let picture = Picture {
        bytes: vec![1],
        jpeg: true,
        width: 2.0,
        height: 3.0,
    };
    inline_picture(&mut xml, &picture, &mut context);
    let xml = xml.finish();
    assert!(xml.starts_with("<w:r><w:drawing><wp:inline"), "{xml}");
    assert!(xml.contains("<wp:docPr id=\"7\" name=\"Picture 7\"/>"), "{xml}");
    assert!(xml.contains("cx=\"25400\" cy=\"38100\""), "{xml}");
    assert_eq!(context.media[0].0, "image1.jpeg");
}
