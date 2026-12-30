//! Tests of `list_label.rs`.

use super::{read_list_label, ListLabel, ListStyle};

fn record(style: u8, level: u8) -> Vec<u8> {
    let mut out = vec![0u8; 108];
    out[10] = style;
    out[11] = level;
    out
}

#[test]
fn reads_style_and_level() {
    assert_eq!(
        read_list_label(&record(9, 0)),
        Some(ListLabel {
            style: ListStyle::Numeric,
            level: 1
        })
    );
    assert_eq!(read_list_label(&record(4, 2)).unwrap().level, 3);
    assert_eq!(read_list_label(&record(0, 3)), None);
    assert_eq!(read_list_label(&record(0xff, 0xff)), None);
    assert_eq!(read_list_label(&[0u8; 96]), None);
}

#[test]
fn writes_labels() {
    let label = |style, level| ListLabel { style, level };
    assert_eq!(label(ListStyle::Bullet, 1).text(&[3]), "\u{2022}");
    assert_eq!(label(ListStyle::Numeric, 1).text(&[12]), "12.");
    assert_eq!(label(ListStyle::UpperAlpha, 1).text(&[28]), "AB.");
    assert_eq!(label(ListStyle::LowerRoman, 1).text(&[14]), "xiv.");
    assert_eq!(label(ListStyle::Legal, 3).text(&[2, 1, 4]), "2.1.4.");
    assert_eq!(label(ListStyle::Harvard, 1).text(&[4]), "IV.");
    assert_eq!(label(ListStyle::Harvard, 2).text(&[2]), "B.");
    assert_eq!(label(ListStyle::Harvard, 5).text(&[1, 1, 1, 1, 7]), "(7)");
}

#[test]
fn reads_every_stored_style_code() {
    let styles = [
        ListStyle::Diamond,
        ListStyle::Bullet,
        ListStyle::Checkbox,
        ListStyle::Harvard,
        ListStyle::Leader,
        ListStyle::Legal,
        ListStyle::UpperAlpha,
        ListStyle::LowerAlpha,
        ListStyle::Numeric,
        ListStyle::UpperRoman,
        ListStyle::LowerRoman,
    ];
    for (code, style) in (1u8..).zip(styles) {
        assert_eq!(
            read_list_label(&record(code, 10)),
            Some(ListLabel { style, level: 11 })
        );
    }
    // A level past 10 is not an outline level: the label sits at level 1.
    assert_eq!(read_list_label(&record(2, 11)).unwrap().level, 1);
}

#[test]
fn writes_symbol_and_letter_labels() {
    let text = |style| ListLabel { style, level: 1 }.text(&[2]);
    assert_eq!(text(ListStyle::Diamond), "\u{25ca}");
    assert_eq!(text(ListStyle::Checkbox), "\u{25a1}");
    assert_eq!(text(ListStyle::Leader), "+");
    assert_eq!(text(ListStyle::LowerAlpha), "b.");
    assert_eq!(text(ListStyle::UpperRoman), "II.");
    // No numbers yet counts as the first item.
    assert_eq!(
        ListLabel {
            style: ListStyle::Numeric,
            level: 1
        }
        .text(&[]),
        "1."
    );
}

#[test]
fn harvard_labels_cycle_numbers_letters_and_numerals_below_level_four() {
    let harvard = |level, n| {
        ListLabel {
            style: ListStyle::Harvard,
            level,
        }
        .text(&[n])
    };
    assert_eq!(harvard(3, 5), "5.");
    assert_eq!(harvard(4, 5), "e.");
    assert_eq!(harvard(6, 3), "(c)");
    assert_eq!(harvard(7, 4), "iv)");
    assert_eq!(harvard(8, 9), "(9)");
}

#[test]
fn roman_numerals_stop_at_3999() {
    let upper = |n| {
        ListLabel {
            style: ListStyle::UpperRoman,
            level: 1,
        }
        .text(&[n])
    };
    assert_eq!(upper(3999), "MMMCMXCIX.");
    assert_eq!(upper(4000), "4000.");
}
