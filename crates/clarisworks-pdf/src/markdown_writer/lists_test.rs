use super::*;
use crate::markdown_writer::paragraphs::Face;

fn text_paragraph(text: &str) -> MdParagraph {
    MdParagraph {
        inlines: vec![Inline::Text {
            text: text.into(),
            face: Face::default(),
            size: 12.0,
        }],
        ..MdParagraph::default()
    }
}

#[test]
fn detects_bullets_and_numbers_followed_by_white_space() {
    assert_eq!(detect_marker("• one"), Some((ListMarker::Bullet, 4)));
    assert_eq!(detect_marker("\t-\ttwo"), Some((ListMarker::Bullet, 3)));
    let ordered = ListMarker::Ordered {
        number: 12,
        delimiter: '.',
    };
    assert_eq!(detect_marker("12. twelve"), Some((ordered, 4)));
    let paren = ListMarker::Ordered {
        number: 3,
        delimiter: ')',
    };
    assert_eq!(detect_marker("3)  three"), Some((paren, 4)));
}

#[test]
fn ignores_text_that_only_looks_like_a_marker() {
    for text in [
        "-5 degrees",
        "1.5 litres",
        "•",
        "- ",
        "1999 was",
        "3.",
        "*bold*",
        "Dear Sir",
    ] {
        assert_eq!(detect_marker(text), None, "{text}");
    }
}

#[test]
fn strips_the_marker_from_the_paragraph() {
    let (marker, rest) = list_item(&text_paragraph("•\tApples")).unwrap();
    assert_eq!(marker, ListMarker::Bullet);
    assert_eq!(rest.plain(), "Apples");
    assert!(list_item(&text_paragraph("Apples")).is_none());
}

#[test]
fn a_ruler_list_label_makes_a_list_item_without_a_typed_marker() {
    let labelled = |style| MdParagraph {
        list: Some(clarisworks::ListLabel { style, level: 1 }),
        ..text_paragraph("Apples")
    };
    let (marker, rest) = list_item(&labelled(clarisworks::ListStyle::Diamond)).unwrap();
    assert_eq!(marker, ListMarker::Bullet);
    assert_eq!(rest.plain(), "Apples");
    let ordered = ListMarker::Ordered {
        number: 1,
        delimiter: '.',
    };
    for style in [clarisworks::ListStyle::Numeric, clarisworks::ListStyle::Harvard] {
        assert_eq!(list_item(&labelled(style)).unwrap().0, ordered, "{style:?}");
    }
}

#[test]
fn ranks_indents_into_depths_one_level_at_a_time() {
    assert_eq!(depths(&[18.0, 36.0, 36.0, 18.0, 72.0]), vec![0, 1, 1, 0, 1]);
    assert_eq!(depths(&[36.0, 0.0]), vec![0, 0]);
    assert_eq!(depths(&[0.0, 36.0, 72.0, 108.0]), vec![0, 1, 2, 3]);
}

#[test]
fn markers_say_which_items_share_a_list() {
    let dot = ListMarker::Ordered {
        number: 1,
        delimiter: '.',
    };
    assert!(dot.same_list(ListMarker::Ordered {
        number: 2,
        delimiter: '.'
    }));
    assert!(!dot.same_list(ListMarker::Bullet));
    assert_eq!(dot.text(), "1.");
    assert_eq!(ListMarker::Bullet.text(), "-");
}
