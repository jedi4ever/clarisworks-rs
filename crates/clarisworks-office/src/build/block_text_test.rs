use super::*;
use clarisworks_render::model::{Rect, TextSegment};

fn segment(x: f32, text: &str, size: f32) -> TextSegment {
    TextSegment {
        x,
        width: f32::from(u16::try_from(text.len()).unwrap()) * size * 0.5,
        text: text.into(),
        style: TextStyle {
            size,
            ..TextStyle::default()
        },
        inline: None,
        field: None,
    }
}

fn block(lines: Vec<TextLine>) -> TextBlock {
    TextBlock {
        rect: Rect {
            x: 100.0,
            y: 200.0,
            width: 300.0,
            height: 20.0,
        },
        lines,
        rotation: None,
    }
}

#[test]
fn each_line_is_a_paragraph_ending_one_descent_below_its_baseline() {
    let text = block(vec![
        TextLine {
            baseline: 212.0,
            segments: vec![segment(100.0, "First", 12.0)],
        },
        TextLine {
            baseline: 230.0,
            segments: vec![segment(110.0, "Second", 12.0)],
        },
        TextLine {
            baseline: 240.0,
            segments: Vec::new(),
        },
    ]);
    let paragraphs = block_paragraphs(&text);
    assert_eq!(paragraphs.len(), 2, "empty lines are left out");
    let d = 12.0 * 0.216;
    let first = paragraphs[0].format.line_height.unwrap();
    assert!((first - (12.0 + d)).abs() < 1e-3, "{first}");
    assert!((paragraphs[1].format.line_height.unwrap() - 18.0).abs() < 1e-3);
    assert!((paragraphs[1].format.left_indent - 10.0).abs() < 1e-3);
    assert!(
        (block_bottom(&text) - (230.0 + d)).abs() < 1e-3,
        "below the last line"
    );
}

#[test]
fn gaps_between_segments_become_tabs_and_touching_segments_join() {
    let mut second = segment(130.0, "b", 10.0);
    second.style.bold = true;
    let text = block(vec![TextLine {
        baseline: 250.0,
        segments: vec![segment(100.0, "aaaaaa", 10.0), second, segment(300.0, "c", 10.0)],
    }]);
    let para = &block_paragraphs(&text)[0];
    assert_eq!(para.format.tabs.len(), 1);
    assert!((para.format.tabs[0].position - 200.0).abs() < 1e-3);
    let texts: Vec<&str> = para
        .runs
        .iter()
        .map(|piece| match piece {
            Piece::Text(text, _) => text.as_str(),
            _ => "",
        })
        .collect();
    assert_eq!(texts, ["aaaaaa", "b", "\tc"]);
    assert!(block_bottom(&text) > 250.0);
}

#[test]
fn overprinted_lines_keep_their_own_height_and_descents_differ_by_face() {
    let text = block(vec![
        TextLine {
            baseline: 212.0,
            segments: vec![segment(100.0, "x", 12.0)],
        },
        TextLine {
            baseline: 212.0,
            segments: vec![segment(100.0, "y", 12.0)],
        },
    ]);
    let paragraphs = block_paragraphs(&text);
    assert!((paragraphs[1].format.line_height.unwrap() - 13.8).abs() < 1e-3);
    let mono = TextStyle {
        family: FontFamily::Mono,
        size: 10.0,
        ..TextStyle::default()
    };
    let sans = TextStyle {
        family: FontFamily::Sans,
        ..mono
    };
    assert!(descent(&mono) > descent(&sans));
}
