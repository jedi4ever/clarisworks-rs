//! The HTML writer's text styles: strike-through alone, shadowed letters, the monospaced
//! family class, and a squeeze that is not a usable number.

use clarisworks_render::model::{PageSize, Rect, RenderItem, RenderPage, TextBlock, TextLine, TextSegment};
use clarisworks_render::style::{FontFamily, TextStyle};
use clarisworks_render::write_html;

fn html_of(style: TextStyle) -> String {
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
                text: "styled".into(),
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
    write_html(&[page])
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
fn strike_through_alone_is_a_line_through_at_the_pdf_bar_thickness() {
    let html = html_of(style(|s| s.strike_through = true));
    assert!(
        html.contains(";text-decoration:line-through;text-decoration-thickness:1pt"),
        "{html}"
    );
}

#[test]
fn shadowed_letters_are_hollow_over_a_text_shadow() {
    let html = html_of(style(|s| s.shadow = true));
    assert!(
        html.contains(";-webkit-text-stroke:0.8pt #000000;color:#ffffff"),
        "{html}"
    );
    assert!(html.contains(";text-shadow:1.6pt 1.6pt #000000"), "{html}");
}

#[test]
fn monospaced_text_gets_the_mono_class_and_a_bad_squeeze_is_ignored() {
    let html = html_of(style(|s| {
        s.family = FontFamily::Mono;
        s.width = f32::INFINITY;
    }));
    assert!(html.contains("class=\"t mono"), "{html}");
    assert!(!html.contains("scaleX"), "{html}");
}
