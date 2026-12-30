//! Charts print their frame and title (public corpus, `make corpus`; skipped when absent):
//! AppleWorks 6 printed `Annual Report`'s chart on a grey ground with its title
//! "Gross Profit ($000)" in a box 10 points below the chart's top (`docs/format/charts.md`).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry};
use std::path::PathBuf;

#[test]
fn a_chart_prints_its_frame_and_title() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Annual Report");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let items = &pages[1].items;
    let title = items.iter().find_map(|item| match item {
        RenderItem::TextBlock(block) => block
            .lines
            .iter()
            .any(|l| l.segments.iter().any(|s| s.text.contains("Gross Profit")))
            .then_some(block),
        _ => None,
    });
    let title = title.expect("the chart title");
    let grey_frame = items.iter().find_map(|item| match item {
        RenderItem::Shape(shape) => match shape.geometry {
            ShapeGeometry::Rectangle(rect)
                if (rect.width - 360.0).abs() < 0.5 && shape.fill.is_some_and(|f| f.red == 221) =>
            {
                Some(rect)
            }
            _ => None,
        },
        _ => None,
    });
    let frame = grey_frame.expect("the chart's grey frame");
    let baseline = title.lines[0].baseline - frame.y;
    assert!(
        (20.0..=24.0).contains(&baseline),
        "title baseline {baseline} below the chart top"
    );
}
