use super::*;
use crate::markdown_writer::paragraphs::Face;

fn paragraph(parts: &[(&str, bool, f32)]) -> MdParagraph {
    MdParagraph {
        inlines: parts
            .iter()
            .map(|(text, bold, size)| Inline::Text {
                text: (*text).into(),
                face: Face {
                    bold: *bold,
                    ..Face::default()
                },
                size: *size,
            })
            .collect(),
        ..MdParagraph::default()
    }
}

#[test]
fn reads_levels_from_heading_style_names() {
    assert_eq!(level_from_style_name("Heading 2"), Some(2));
    assert_eq!(level_from_style_name("Heading"), Some(2));
    assert_eq!(level_from_style_name("Title"), Some(1));
    assert_eq!(level_from_style_name("Res: Title"), Some(1));
    assert_eq!(level_from_style_name("Res: Section Headings"), Some(2));
    assert_eq!(level_from_style_name("Kop 3"), Some(3));
    assert_eq!(level_from_style_name("Überschrift 1"), Some(1));
    assert_eq!(level_from_style_name("Titre 9"), Some(6));
    assert_eq!(level_from_style_name("見出し1"), Some(1));
    assert_eq!(level_from_style_name("Header 1"), Some(1));
    assert_eq!(level_from_style_name("Header2"), Some(2));
}

#[test]
fn ignores_style_names_that_are_not_headings() {
    for name in [
        "Header",
        "Footer",
        "Body",
        "Default",
        "Koptekst",
        "Topic header",
        "Bullet 1",
        "Kopfzeile",
    ] {
        assert_eq!(level_from_style_name(name), None, "{name}");
    }
}

fn body(n: usize) -> Vec<MdParagraph> {
    (0..n)
        .map(|_| paragraph(&[("Some ordinary body text here.", false, 12.0)]))
        .collect()
}

#[test]
fn guesses_short_bold_larger_paragraphs_by_size_rank() {
    let mut all = body(6);
    all.push(paragraph(&[("Chapter One", true, 24.0)]));
    all.push(paragraph(&[("Section", true, 14.0), (" ", false, 12.0)]));
    let refs: Vec<&MdParagraph> = all.iter().collect();
    let guess = HeadingGuess::new(&refs);
    assert_eq!(guess.level(&all[6]), Some(1));
    assert_eq!(guess.level(&all[7]), Some(2));
    assert_eq!(guess.level(&all[0]), None);
}

#[test]
fn does_not_guess_mixed_long_or_sentence_paragraphs() {
    let mut all = body(9);
    all.push(paragraph(&[("Half ", true, 18.0), ("plain", false, 18.0)]));
    all.push(paragraph(&[("This one ends like a sentence.", true, 18.0)]));
    all.push(paragraph(&[(&"Long ".repeat(20), true, 18.0)]));
    all.push(paragraph(&[("Same size", true, 12.5)]));
    all.push(paragraph(&[("1999", true, 18.0)]));
    let refs: Vec<&MdParagraph> = all.iter().collect();
    let guess = HeadingGuess::new(&refs);
    assert!(all[9..].iter().all(|p| guess.level(p).is_none()));
}

#[test]
fn does_not_guess_in_documents_made_of_big_bold_lines() {
    let mut all = body(2);
    all.push(paragraph(&[("SALE", true, 36.0)]));
    all.push(paragraph(&[("Today", true, 30.0)]));
    let refs: Vec<&MdParagraph> = all.iter().collect();
    let guess = HeadingGuess::new(&refs);
    assert_eq!(guess.level(&all[2]), None);
}
