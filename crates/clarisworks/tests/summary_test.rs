//! The document summary (title, author, keywords…) from the header.

mod support;

use clarisworks::{parse, DocumentSummary};
use support::summary::file_with_summary;

#[test]
fn reads_the_six_summary_strings_of_a_v5_file() {
    let file = file_with_summary(
        5,
        [b"Budget", b"Finance", b"Yearly plan", b"Ann", b"1.0", b"money"],
    );
    let summary = parse(&file).unwrap().summary.expect("summary");
    assert_eq!(
        summary,
        DocumentSummary {
            title: b"Budget".to_vec(),
            category: b"Finance".to_vec(),
            description: b"Yearly plan".to_vec(),
            author: b"Ann".to_vec(),
            version: b"1.0".to_vec(),
            keywords: b"money".to_vec(),
        }
    );
}

#[test]
fn reads_v4_and_v6_offsets_and_skips_empty_strings() {
    for generation in [4, 6] {
        let file = file_with_summary(generation, [b"", b"", b"", b"user", b"", b""]);
        let summary = parse(&file).unwrap().summary.expect("summary");
        assert_eq!(summary.author, b"user");
        assert_eq!(summary.title, b"");
    }
}

#[test]
fn an_all_empty_summary_is_none() {
    let file = file_with_summary(6, [b""; 6]);
    assert_eq!(parse(&file).unwrap().summary, None);
}

#[test]
fn a_string_whose_length_byte_disagrees_is_not_a_summary() {
    let mut file = file_with_summary(5, [b"Budget", b"", b"", b"", b"", b""]);
    file[0x158 + 4] = 3; // Pascal length must be the word minus one.
    assert_eq!(parse(&file).unwrap().summary, None);
}

#[test]
fn older_generations_have_no_header_summary() {
    let file = support::header(2, 0, 2048);
    assert_eq!(parse(&file).unwrap().summary, None);
}

#[test]
fn truncating_the_summary_never_panics() {
    let file = file_with_summary(5, [b"Budget", b"Finance", b"Plan", b"Ann", b"1", b"k"]);
    for len in 0..file.len() {
        let _ = parse(&file[..len]);
    }
}
