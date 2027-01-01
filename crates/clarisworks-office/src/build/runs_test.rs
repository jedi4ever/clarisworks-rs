use super::*;
use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::internals::inline_object::InlineTextBox;
use clarisworks_render::model::{ImageItem, RgbaImage};
use clarisworks_render::style::{StyledText, TextStyle};
use std::sync::Arc;

fn run(text: &str, field: Option<RunField>) -> StyledText {
    StyledText {
        field,
        ..StyledText::plain(text, TextStyle::default())
    }
}

fn image_item(x: f32) -> RenderItem {
    RenderItem::Image(ImageItem {
        rect: Rect {
            x,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        },
        image: RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![255, 0, 0, 255],
            jpeg: None,
            pdf: None,
        },
        rotation: None,
        mirrored: false,
    })
}

fn object(items: Vec<RenderItem>, text_boxes: Vec<InlineTextBox>) -> StyledText {
    let object = InlineObject {
        width: 10.0,
        height: 10.0,
        items,
        text_boxes,
    };
    StyledText {
        inline: Some(Arc::new(object)),
        ..StyledText::plain(OBJECT_CHARACTER.to_string(), TextStyle::default())
    }
}

#[test]
fn runs_fields_notes_and_inline_graphics() {
    let fonts = FontSet::bundled().unwrap();
    let converter = RunConverter {
        measure: &fonts,
        notes: HashMap::from([(1, 1)]),
    };
    let text_box = InlineTextBox {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        },
        paragraphs: vec![Paragraph {
            runs: vec![run("x", None)],
            ..Paragraph::default()
        }],
    };
    let paragraph = Paragraph {
        runs: vec![
            run("Page ", None),
            run("9", Some(RunField::PageNumber)),
            run("99", Some(RunField::PageCount)),
            run("1", Some(RunField::NoteAnchor { number: 1 })),
            run("[2]", Some(RunField::NoteAnchor { number: 2 })),
            object(vec![image_item(0.0)], Vec::new()),
            object(vec![image_item(3.0)], vec![text_box]),
            run("\u{fffc}", None),
        ],
        page_break_before: true,
        ..Paragraph::default()
    };
    let para = converter.paragraph(&paragraph);
    assert!(para.page_break_before && para.mark.is_some());
    let kinds: Vec<String> = para
        .runs
        .iter()
        .map(|piece| match piece {
            Piece::Text(text, _) => format!("text {text}"),
            Piece::Field(kind, _) => format!("{kind:?}"),
            Piece::NoteRef(id, _) => format!("note {id}"),
            Piece::Picture(picture) => format!("picture {}", picture.bytes.starts_with(b"\x89PNG")),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "text Page ",
            "Page",
            "Pages",
            "note 1",
            "text [2]",
            "picture true",
            "picture true"
        ]
    );
}
