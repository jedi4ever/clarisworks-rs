use super::*;
use crate::docx::model::{AnchorKind, Anchored, FieldKind, Picture};
use clarisworks_render::model::Rect;
use clarisworks_render::style::{TabStop, TextStyle};

fn written(para: &Para, section: Option<&str>) -> String {
    let mut xml = Xml::fragment();
    let mut context = PartContext::new(Vec::new(), 1);
    paragraph(&mut xml, para, &mut context, section);
    xml.finish()
}

fn tab(position: f32, alignment: TabAlignment) -> TabStop {
    TabStop {
        position,
        alignment,
        decimal: '.',
        leader: None,
    }
}

#[test]
fn hanging_indent_with_tab_stops() {
    let para = Para {
        format: ParagraphFormat {
            left_indent: 144.0,
            first_line_indent: -72.0,
            tabs: vec![
                tab(144.0, TabAlignment::Left),
                tab(300.0, TabAlignment::Decimal),
                TabStop {
                    leader: Some('.'),
                    ..tab(400.0, TabAlignment::Right)
                },
                TabStop {
                    leader: Some('-'),
                    ..tab(410.0, TabAlignment::Center)
                },
                TabStop {
                    leader: Some('_'),
                    ..tab(420.0, TabAlignment::Left)
                },
            ],
            ..ParagraphFormat::default()
        },
        runs: vec![Piece::Text("1.\tItem".into(), TextStyle::default())],
        ..Para::default()
    };
    let xml = written(&para, None);
    assert!(xml.contains("<w:tab w:val=\"left\" w:pos=\"2880\"/>"), "{xml}");
    assert!(xml.contains("<w:tab w:val=\"decimal\" w:pos=\"6000\"/>"), "{xml}");
    assert!(xml.contains("w:pos=\"8000\" w:leader=\"dot\""), "{xml}");
    assert!(
        xml.contains("w:val=\"center\" w:pos=\"8200\" w:leader=\"hyphen\""),
        "{xml}"
    );
    assert!(xml.contains("w:leader=\"underscore\""), "{xml}");
    assert!(
        xml.contains("<w:ind w:left=\"2880\" w:right=\"0\" w:hanging=\"1440\"/>"),
        "{xml}"
    );
}

#[test]
fn exact_and_multiple_line_spacing_with_space_around() {
    let exact = ParagraphFormat {
        line_height: Some(18.0),
        space_before: 10.0,
        space_after: 6.0,
        alignment: Alignment::Justify,
        ..ParagraphFormat::default()
    };
    let xml = written(
        &Para {
            format: exact,
            ..Para::default()
        },
        None,
    );
    assert!(
        xml.contains("<w:spacing w:before=\"200\" w:after=\"120\" w:line=\"360\" w:lineRule=\"exact\"/>"),
        "{xml}"
    );
    assert!(xml.contains("<w:jc w:val=\"both\"/>"), "{xml}");
    let double = ParagraphFormat {
        line_spacing: 2.0,
        first_line_indent: 18.0,
        alignment: Alignment::Center,
        ..ParagraphFormat::default()
    };
    let xml = written(
        &Para {
            format: double,
            ..Para::default()
        },
        None,
    );
    assert!(xml.contains("w:line=\"480\" w:lineRule=\"auto\""), "{xml}");
    assert!(xml.contains("w:firstLine=\"360\""), "{xml}");
    assert!(xml.contains("<w:jc w:val=\"center\"/>"), "{xml}");
}

#[test]
fn breaks_mark_style_section_fields_and_objects() {
    let para = Para {
        page_break_before: true,
        column_break_before: true,
        mark: Some(TextStyle::default()),
        format: ParagraphFormat {
            alignment: Alignment::Right,
            ..ParagraphFormat::default()
        },
        runs: vec![
            Piece::Field(FieldKind::Page, TextStyle::default()),
            Piece::NoteRef(1, TextStyle::default()),
            Piece::Picture(Picture {
                bytes: vec![1, 2, 3],
                jpeg: false,
                width: 10.0,
                height: 20.0,
            }),
        ],
        anchored: vec![Anchored {
            rect: Rect::default(),
            behind: false,
            kind: AnchorKind::Picture(Picture {
                bytes: vec![4],
                jpeg: true,
                width: 1.0,
                height: 1.0,
            }),
        }],
    };
    let xml = written(&para, Some("<w:sectPr/>"));
    assert!(xml.contains("<w:pageBreakBefore/>"), "{xml}");
    assert!(xml.contains("<w:br w:type=\"column\"/>"), "{xml}");
    assert!(xml.contains("<w:sectPr/></w:pPr>"), "{xml}");
    assert!(xml.contains("<w:jc w:val=\"right\"/><w:rPr>"), "{xml}");
    assert!(xml.contains("<wp:anchor") && xml.contains("<wp:inline"), "{xml}");
    assert!(xml.contains("w:footnoteReference"), "{xml}");
}
