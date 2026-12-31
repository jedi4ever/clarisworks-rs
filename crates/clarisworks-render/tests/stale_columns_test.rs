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

fn column(first_char: u32, lines: i16) -> ColumnSpec {
    ColumnSpec {
        first_char,
        width: 468,
        height: 648,
        lines,
        used_height: 0,
        order: 0,
    }
}

/// The body of `generation` with saved columns of `lines` lines (first) and 2 (last, from "c").
fn body(generation: u8, lines: i16) -> Vec<u8> {
    let frame = text_frame(&TextFrameSpec::main(generation, vec![TEXT]));
    let frame = with_stored_columns(frame, generation, &[column(0, lines), column(4, 2)]);
    document(generation, &[frame])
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
fn appleworks_6_keeps_its_saved_columns_whatever_they_count() {
    assert_eq!(page_texts(&body(6, 3)), ["a|b", "c|d"]);
}
