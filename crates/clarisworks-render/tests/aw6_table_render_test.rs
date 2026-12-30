//! AppleWorks 6 tables drawn where their graphics object sits (`aw6_table_items`), from the
//! synthetic documents AppleWorks 6 made in the emulator (`clarisworks` fixtures): border
//! segments from the table's corner, cell fills and border lines from the cells' styles, and
//! the cell text inside its cell.

use clarisworks::{parse, Document, Encoding, GraphStyle};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry, ShapeItem};
use clarisworks_render::style::Rgb;

fn fixture(name: &str) -> Document {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../clarisworks/tests/fixtures/aw6-tables")
            .join(name);
    parse(&std::fs::read(path).expect("fixture")).unwrap()
}

fn shapes(doc: &Document) -> Vec<ShapeItem> {
    let pages = build_pages(doc, Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

fn texts(doc: &Document) -> Vec<String> {
    let pages = build_pages(doc, Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(
                block
                    .lines
                    .iter()
                    .flat_map(|l| l.segments.iter().map(|s| s.text.as_str()))
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

#[test]
fn a_two_by_three_table_draws_its_seventeen_borders_from_its_corner_and_its_cell_text() {
    let doc = fixture("table-2x3-text.cwk");
    let lines: Vec<ShapeItem> = shapes(&doc);
    assert_eq!(lines.len(), 17);
    for line in &lines {
        let ShapeGeometry::Line { from, to } = line.geometry else {
            unreachable!("borders are lines: {:?}", line.geometry)
        };
        for (x, y) in [from, to] {
            assert!(
                (72.0..=538.0).contains(&x) && (72.0..=123.0).contains(&y),
                "{from:?} {to:?}"
            );
        }
        assert_eq!(
            (line.stroke, line.stroke_width, line.fill),
            (Some(Rgb::BLACK), 1.0, None)
        );
    }
    assert!(
        texts(&doc).iter().any(|t| t == "a1b1c1a2b2c2"),
        "{:?}",
        texts(&doc)
    );
}

/// The lookup id of a style that names an existing graphic style, and that graphic's index.
fn style_with_graphic(doc: &Document) -> (i16, usize) {
    (0..512)
        .find_map(|id| {
            let graphic = usize::try_from(doc.styles.style(id)?.graphic_id).ok()?;
            (graphic < doc.styles.graphics.len()).then_some((id, graphic))
        })
        .expect("a style with a graphic style")
}

#[test]
fn cell_and_border_styles_give_the_fill_and_the_line() {
    let mut doc = fixture("table-1x1-long.cwk");
    let (id, graphic) = style_with_graphic(&doc);
    // Yellow fill, 3-point red line, plain colours.
    let style = GraphStyle {
        line_width: 3,
        line_color_index: 6,
        fill_color_index: 4,
        line_pattern: 0,
        fill_pattern: 0,
    };
    doc.styles.graphics[graphic] = style;
    let table = &mut doc.aw6_tables[0];
    table.cells[0].style = Some(id);
    table.borders[0].style = Some(id);
    table.borders[1].style = Some(i16::MAX); // resolves to no style: 1-point black
    table.borders[2].style = None;
    table.borders[3].style = None;
    let drawn = shapes(&doc);
    let yellow = Rgb {
        red: 255,
        green: 255,
        blue: 0,
    };
    let red = Rgb {
        red: 0xdd,
        green: 0,
        blue: 0,
    };
    let fill = drawn.iter().find(|s| s.fill.is_some()).expect("the cell fill");
    assert_eq!(fill.fill, Some(yellow));
    assert!(
        matches!(fill.geometry, ShapeGeometry::Rectangle(r) if (r.x - 72.0).abs() < 0.01 && (r.y - 72.0).abs() < 0.01)
    );
    let widths: Vec<(Option<Rgb>, f32)> = drawn
        .iter()
        .filter(|s| s.fill.is_none())
        .map(|s| (s.stroke, s.stroke_width))
        .collect();
    assert_eq!(
        widths,
        [
            (Some(red), 3.0),
            (Some(Rgb::BLACK), 1.0),
            (Some(Rgb::BLACK), 1.0),
            (Some(Rgb::BLACK), 1.0)
        ]
    );

    // A style without a line drops its border; a fill of pattern 1 is no fill.
    doc.styles.graphics[graphic] = GraphStyle {
        line_width: 0,
        fill_pattern: 1,
        ..style
    };
    let drawn = shapes(&doc);
    assert_eq!(drawn.len(), 3, "{drawn:?}");
    assert!(drawn.iter().all(|s| s.fill.is_none()));
}
