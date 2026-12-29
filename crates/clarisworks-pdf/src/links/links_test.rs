use super::{bookmark_anchor, mark_edges, marks_at, LinkTable, LinkTarget, TextMarks};
use crate::markdown_writer::test_doc::{body_document, text_mark, url_mark};
use clarisworks::{Encoding, MarkKind};

fn doc() -> clarisworks::Document {
    let mut doc = body_document(b"Top of page\rVisit us\rBack", Vec::new(), Vec::new());
    doc.marks = vec![
        text_mark(10, b"Top", MarkKind::Bookmark, 0, 1),
        url_mark(11, "http://www.claris.com", 12, 20),
        text_mark(12, b"Back", MarkKind::DocumentLink { bookmark: Some(10) }, 21, 25),
        text_mark(
            13,
            b"Elsewhere",
            MarkKind::DocumentLink { bookmark: None },
            21,
            25,
        ),
        url_mark(14, "javascript:alert(1)", 0, 3),
        text_mark(
            15,
            b"Missing",
            MarkKind::DocumentLink { bookmark: Some(99) },
            0,
            3,
        ),
    ];
    doc
}

#[test]
fn resolves_urls_and_links_to_bookmarks_and_drops_the_rest() {
    let table = LinkTable::from_document(&doc(), Encoding::MacRoman);
    assert_eq!(table.target(0), None);
    assert_eq!(
        table.target(1),
        Some(&LinkTarget::Url("http://www.claris.com".into()))
    );
    assert_eq!(table.target(2), Some(&LinkTarget::Bookmark(0)));
    assert_eq!(table.target(3), None);
    assert_eq!(table.target(4), None, "javascript: is refused");
    assert_eq!(table.target(5), None, "no such bookmark");
    assert_eq!(table.target(99), None);
    assert_eq!(table.name(0), Some("Top"));
    assert!(!table.is_empty());
    assert!(LinkTable::default().is_empty());
    assert_eq!(bookmark_anchor(3), "bookmark-3");
}

#[test]
fn a_later_bookmark_takes_over() {
    let mut doc = doc();
    doc.marks
        .push(text_mark(16, b"Second", MarkKind::Bookmark, 12, 13));
    let frame = &doc.text_frames[0];
    assert_eq!(marks_at(&doc, frame, 11).bookmark, Some(0));
    assert_eq!(marks_at(&doc, frame, 12).bookmark, Some(6));
    assert_eq!(marks_at(&doc, frame, 24).bookmark, Some(6));
}

#[test]
fn finds_the_marks_over_a_character_and_the_edges_between_them() {
    let doc = doc();
    let frame = &doc.text_frames[0];
    assert_eq!(
        marks_at(&doc, frame, 0),
        TextMarks {
            link: Some(4),
            bookmark: Some(0)
        }
    );
    assert_eq!(marks_at(&doc, frame, 12).link, Some(1));
    assert_eq!(
        marks_at(&doc, frame, 20),
        TextMarks {
            link: None,
            bookmark: Some(0)
        },
        "a bookmark lasts until the next one"
    );
    assert_eq!(
        marks_at(&doc, frame, 21).link,
        Some(2),
        "the first mark listed wins"
    );
    assert_eq!(mark_edges(&doc, frame), vec![0, 3, 12, 20, 21, 25]);
}
