use super::{assign, render_placed, PagePicture, PicturePlaces};
use crate::markdown_writer::inline::{InlineContext, NoteNumbers};
use crate::markdown_writer::paragraphs::{Face, Inline, MdParagraph};
use std::collections::BTreeMap;

fn picture(index: usize, page: usize, top: f32) -> PagePicture {
    PagePicture { index, page, top }
}

#[test]
fn a_picture_goes_after_the_last_paragraph_starting_above_it() {
    // Paragraphs at page 0 y 72 and 300, an empty one, page 1 y 72.
    let paragraphs = [Some((0, 72.0)), Some((0, 300.0)), None, Some((1, 72.0))];
    let places = assign(
        &paragraphs,
        &[
            picture(4, 0, 10.0),
            picture(5, 0, 200.0),
            picture(6, 0, 500.0),
            picture(7, 1, 400.0),
            picture(8, 3, 0.0),
        ],
    );
    assert_eq!(places.before, vec![4]);
    assert_eq!(
        places.after,
        BTreeMap::from([(0, vec![5]), (1, vec![6]), (3, vec![7, 8])])
    );
    assert_eq!(assign(&[], &[picture(1, 0, 0.0)]).before, vec![1]);
}

fn text(text: &str) -> MdParagraph {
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
fn rendering_puts_the_pictures_between_the_paragraphs() {
    let paragraphs = [text("One"), text("Two"), text("Three")];
    let places = PicturePlaces {
        before: vec![1],
        after: BTreeMap::from([(1, vec![2, 3]), (9, vec![4])]),
    };
    let mut notes = NoteNumbers::default();
    let mut picture = |index: usize| (index != 3).then(|| format!("![picture {index}](p{index}.png)"));
    let mut context = InlineContext {
        html_underline: false,
        note_zones: &[],
        notes: &mut notes,
        picture: &mut picture,
        links: None,
    };
    let blocks = render_placed(&paragraphs, &places, None, &mut context);
    assert_eq!(
        blocks,
        [
            "![picture 1](p1.png)",
            "One",
            "Two",
            "![picture 2](p2.png)",
            "Three",
            "![picture 4](p4.png)"
        ]
    );
}
