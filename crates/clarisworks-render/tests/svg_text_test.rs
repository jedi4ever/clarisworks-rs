//! The SVG writer's text: font stacks, italics, narrow fonts squeezed from the segment's
//! start, underline, double underline and strike-through bars at the PDF writer's offsets,
//! and the fallbacks for sizes and widths that are not usable.

use clarisworks_render::model::{PageSize, Rect, RenderItem, RenderPage, TextBlock, TextLine, TextSegment};
use clarisworks_render::style::{FontFamily, TextStyle};
use clarisworks_render::write_svg;

fn svg_of(text: &str, style: TextStyle) -> String {
    let block = TextBlock {
        rect: Rect {
            x: 10.0,
            y: 10.0,
            width: 200.0,
            height: 30.0,
        },
        lines: vec![TextLine {
            baseline: 30.0,
            segments: vec![TextSegment {
                x: 10.0,
                width: 80.0,
                text: text.into(),
                style,
                inline: None,
                field: None,
            }],
        }],
        rotation: None,
    };
    let page = RenderPage {
        size: PageSize {
            width: 300.0,
            height: 100.0,
        },
        items: vec![RenderItem::TextBlock(block)],
        clip: None,
    };
    write_svg(&[page]).remove(0)
}

fn style(change: impl FnOnce(&mut TextStyle)) -> TextStyle {
    let mut style = TextStyle {
        size: 20.0,
        ..TextStyle::default()
    };
    change(&mut style);
    style
}

#[test]
fn monospaced_italic_text_names_its_font_stack_and_style() {
    let svg = svg_of(
        "code",
        style(|s| {
            s.family = FontFamily::Mono;
            s.italic = true;
        }),
    );
    assert!(
        svg.contains("'Liberation Mono', 'Courier New', Cousine, Courier, monospace"),
        "{svg}"
    );
    assert!(svg.contains(" font-style=\"italic\""), "{svg}");
}

#[test]
fn a_narrow_font_is_squeezed_from_the_segment_start() {
    let svg = svg_of("narrow", style(|s| s.width = 0.5));
    // x' = 0.5 x + 10 (1 - 0.5): the segment's start stays at x = 10.
    assert!(svg.contains(" transform=\"matrix(0.5 0 0 1 5 0)\""), "{svg}");
    let unusable = svg_of("wide", style(|s| s.width = f32::NAN));
    assert!(
        !unusable.contains("matrix("),
        "a width that is not a number draws unsqueezed: {unusable}"
    );
}

#[test]
fn double_underline_and_strike_through_are_bars_at_the_pdf_offsets() {
    // Size 20: bars 1 point thick, the underline 2.4 under the baseline (30), the second
    // bar 2 points lower, the strike 6 points above the baseline.
    let svg = svg_of(
        "bars",
        style(|s| {
            s.underline = true;
            s.double_underline = true;
            s.strike_through = true;
        }),
    );
    for y in ["32.4", "34.4", "24"] {
        assert!(
            svg.contains(&format!(
                "<rect x=\"10\" y=\"{y}\" width=\"80\" height=\"1\" fill=\"#000000\"/>"
            )),
            "bar at {y}: {svg}"
        );
    }
}

#[test]
fn empty_text_writes_nothing_and_an_unusable_size_falls_back_to_twelve_points() {
    let empty = svg_of("", style(|_| {}));
    assert!(!empty.contains("<text"), "{empty}");
    let sizeless = svg_of("tiny", style(|s| s.size = 0.0));
    assert!(sizeless.contains("font-size=\"12\""), "{sizeless}");
}
