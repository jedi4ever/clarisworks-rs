//! Saved column starts of a file from before AppleWorks 6 (ADR 0061): kept while each full
//! saved column holds as many lines as ours, dropped (the text re-flowed) when one does not.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage};
use support::stored_columns::{with_stored_columns, ColumnSpec};
use support::{document, text_frame, TextFrameSpec};

/// Four one-line paragraphs "a" to "d"; "c" starts at character 4.
const TEXT: &[u8] = b"a\rb\rc\rd\0";

fn column(first_char: u32, lines: i16, used_height: i16) -> ColumnSpec {
    ColumnSpec {
        first_char,
        width: 468,
        height: 648,
        lines,
        used_height,
        order: 0,
    }
}

/// The body of `generation` with saved columns of `lines` lines in `used` points (first) and 2
/// (last, from "c").
fn body_of(generation: u8, lines: i16, used: i16) -> Vec<u8> {
    let frame = text_frame(&TextFrameSpec::main(generation, vec![TEXT]));
    let columns = [column(0, lines, used), column(4, 2, 0)];
    document(generation, &[with_stored_columns(frame, generation, &columns)])
}

/// The body with a first saved column of `lines` lines as tall as our lines "a" and "b".
fn body(generation: u8, lines: i16) -> Vec<u8> {
    body_of(generation, lines, two_lines())
}

/// The height our lines "a" and "b" take: two line steps of the AppleWorks 6 layout.
fn two_lines() -> i16 {
    let doc = parse(&body_of(6, 2, 0)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let baselines: Vec<f32> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block.lines.iter().map(|l| l.baseline)),
            _ => None,
        })
        .flatten()
        .collect();
    #[allow(clippy::cast_possible_truncation)] // a line step of a few points
    let height = (2.0 * (baselines[1] - baselines[0])).round() as i16;
    height
}

/// The body text of each page.
fn page_texts(bytes: &[u8]) -> Vec<String> {
    let pages: Vec<RenderPage> = build_pages(&parse(bytes).unwrap(), Encoding::MacRoman).unwrap();
    pages
        .iter()
        .map(|page| {
            let lines = page.items.iter().filter_map(|item| match item {
                RenderItem::TextBlock(block) => Some(&block.lines),
                _ => None,
            });
            lines
                .flatten()
                .map(|line| line.segments.iter().map(|s| s.text.as_str()).collect::<String>())
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect()
}

#[test]
fn saved_columns_whose_line_counts_are_ours_keep_their_page_starts() {
    // "a" and "b" are the two lines the first saved column says it holds: "c" starts page 2.
    assert_eq!(page_texts(&body(5, 2)), ["a|b", "c|d"]);
}

#[test]
fn a_saved_column_of_another_line_count_is_re_flowed() {
    // Saved with three lines where ours are two: an older layout, so the text flows on.
    assert_eq!(page_texts(&body(5, 3)), ["a|b|c|d"]);
    assert_eq!(page_texts(&body(4, 3)), ["a|b|c|d"]);
}

#[test]
fn a_saved_column_of_another_height_is_re_flowed() {
    // ADR 0074: the line count agrees but the saved lines took far more room (an older
    // layout's line heights), so AppleWorks 6 fills the page with more.
    assert_eq!(page_texts(&body_of(5, 2, two_lines() + 40)), ["a|b|c|d"]);
}

#[test]
fn appleworks_6_keeps_its_saved_columns_whatever_they_count() {
    assert_eq!(page_texts(&body(6, 3)), ["a|b", "c|d"]);
}
