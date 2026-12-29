//! Bookmarks, URL links and document links (`MARK` zone of the end table).

mod support;

use clarisworks::{parse, MarkAnchor, MarkKind};
use support::marks::{file_with_marks, link_payload, mark_list, mark_zone, AnchorSpec, MarkSpec};

fn sample_zone() -> Vec<u8> {
    let urls = mark_list(
        *b"LURL",
        &[MarkSpec {
            id: 0x729c,
            name: b"Claris",
            payload: b"http://www.claris.com".to_vec(),
            anchor: AnchorSpec::Text {
                zone: 1,
                start: 10,
                end: 16,
            },
        }],
    );
    let books = mark_list(
        *b"Book",
        &[MarkSpec {
            id: 0x729d,
            name: b"Top",
            payload: Vec::new(),
            anchor: AnchorSpec::Text {
                zone: 1,
                start: 0,
                end: 1,
            },
        }],
    );
    let links = mark_list(
        *b"LDOC",
        &[
            MarkSpec {
                id: 0x72a2,
                name: b"Back",
                payload: link_payload(0x729d),
                anchor: AnchorSpec::Text {
                    zone: 1,
                    start: 20,
                    end: 24,
                },
            },
            MarkSpec {
                id: 0x72a3,
                name: b"Other",
                payload: vec![7; 600],
                anchor: AnchorSpec::Object { zone: 4, index: 1 },
            },
            MarkSpec {
                id: 0x72a4,
                name: b"Loose",
                payload: Vec::new(),
                anchor: AnchorSpec::None,
            },
        ],
    );
    mark_zone(&[urls, books, links])
}

#[test]
fn reads_urls_bookmarks_and_document_links_of_a_v5_file() {
    let doc = parse(&file_with_marks(5, &sample_zone())).unwrap();
    let marks = &doc.marks;
    assert_eq!(marks.len(), 5);
    assert_eq!(marks[0].id, 0x729c);
    assert_eq!(marks[0].name, b"Claris");
    assert_eq!(
        marks[0].kind,
        MarkKind::Url {
            target: b"http://www.claris.com".to_vec()
        }
    );
    assert_eq!(
        marks[0].anchor,
        MarkAnchor::Text {
            zone_id: 1,
            start: 10,
            end: 16
        }
    );
    assert_eq!(marks[1].kind, MarkKind::Bookmark);
    assert_eq!(
        marks[2].kind,
        MarkKind::DocumentLink {
            bookmark: Some(0x729d)
        }
    );
    assert_eq!(marks[3].kind, MarkKind::DocumentLink { bookmark: None });
    assert_eq!(marks[3].anchor, MarkAnchor::Object { zone_id: 4, index: 1 });
    assert_eq!(marks[4].anchor, MarkAnchor::Unplaced);
    assert_eq!(doc.bookmark(0x729d).map(|m| m.name.as_slice()), Some(&b"Top"[..]));
    assert_eq!(doc.text_marks(1).count(), 3);
}

#[test]
fn other_generations_and_files_without_marks_have_none() {
    assert_eq!(parse(&file_with_marks(6, &sample_zone())).unwrap().marks.len(), 0);
    assert_eq!(parse(&support::header(5, 1, 0x600)).unwrap().marks.len(), 0);
}

#[test]
fn a_mark_that_does_not_validate_ends_the_list() {
    let bad_anchor = mark_list(
        *b"Book",
        &[MarkSpec {
            id: 1,
            name: b"Backwards",
            payload: Vec::new(),
            anchor: AnchorSpec::Text {
                zone: 1,
                start: 9,
                end: 2,
            },
        }],
    );
    let doc = parse(&file_with_marks(5, &mark_zone(&[bad_anchor]))).unwrap();
    assert_eq!(doc.marks.len(), 0);
}

#[test]
fn truncating_the_zone_at_every_length_never_panics() {
    let zone = sample_zone();
    for len in 0..zone.len() {
        let doc = parse(&file_with_marks(5, &zone[..len])).unwrap();
        assert!(doc.marks.len() <= 5);
    }
}
