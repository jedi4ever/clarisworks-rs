//! Charts print their frame, plot and title (public corpus, `make corpus`; skipped when
//! absent): AppleWorks 6 printed `Annual Report`'s chart on a grey ground with its title
//! "Gross Profit ($000)" centred in a box 10 points below the chart's top, its 12-point
//! baseline 25 points below that top, and value labels $0 to $7,000 by $1,000 18 points
//! apart (`docs/format/charts.md`).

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
        (23.0..=26.0).contains(&baseline),
        "title baseline {baseline} below the chart top"
    );
}

#[test]
fn a_chart_prints_its_value_labels_from_its_saved_scale() {
    let path = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it"))
        .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Annual Report");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let labels: Vec<(String, f32)> = pages[1]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => {
                let line = block.lines.first()?;
                let text = &line.segments.first()?.text;
                text.starts_with('$').then(|| (text.clone(), line.baseline))
            }
            _ => None,
        })
        .collect();
    let names: Vec<&str> = labels.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        names,
        ["$7,000", "$6,000", "$5,000", "$4,000", "$3,000", "$2,000", "$1,000", "$0"]
    );
    assert!((labels[7].1 - labels[0].1 - 126.0).abs() < 0.5, "{labels:?}");
}
