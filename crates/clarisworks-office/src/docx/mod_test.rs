use super::model::{AnchorKind, Anchored, Picture, Piece, Section, Table};
use super::*;
use clarisworks_render::model::Rect;
use clarisworks_render::style::TextStyle;
use std::io::Read;

fn text(text: &str) -> Para {
    Para {
        runs: vec![Piece::Text(text.into(), TextStyle::default())],
        ..Para::default()
    }
}

fn read(bytes: &[u8], name: &str) -> Option<String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut file = archive.by_name(name).ok()?;
    let mut out = Vec::new();
    file.read_to_end(&mut out).unwrap();
    Some(String::from_utf8_lossy(&out).into_owned())
}

fn picture() -> Picture {
    Picture {
        bytes: vec![0x89, b'P'],
        jpeg: false,
        width: 10.0,
        height: 10.0,
    }
}

#[test]
fn an_empty_document_is_a_valid_package_with_one_section() {
    let bytes = write_docx(&DocxDocument::default()).unwrap();
    let body = read(&bytes, "word/document.xml").unwrap();
    assert!(body.contains("<w:body><w:sectPr>"), "{body}");
    assert!(read(&bytes, "[Content_Types].xml")
        .unwrap()
        .contains("document.main+xml"));
    assert!(read(&bytes, "word/footnotes.xml").is_none());
    assert_eq!(
        bytes,
        write_docx(&DocxDocument::default()).unwrap(),
        "deterministic"
    );
}

#[test]
fn sections_headers_footers_notes_and_media_become_parts() {
    let mut header = text("Head");
    header.runs.push(Piece::Picture(picture()));
    let first = Section {
        header: vec![header],
        footer: vec![text("Foot")],
        blocks: vec![Block::Paragraph(text("One"))],
        ..Section::default()
    };
    let mut body = text("Two");
    body.anchored.push(Anchored {
        rect: Rect::default(),
        behind: false,
        kind: AnchorKind::Picture(picture()),
    });
    let second = Section {
        new_page: true,
        blocks: vec![Block::Paragraph(body), Block::Table(Table::default())],
        ..Section::default()
    };
    let third = Section {
        blocks: vec![Block::Table(Table::default())],
        ..Section::default()
    };
    let document = DocxDocument {
        sections: vec![first, second, third],
        footnotes: vec![vec![text("Note")]],
        ..DocxDocument::default()
    };
    let bytes = write_docx(&document).unwrap();
    let body = read(&bytes, "word/document.xml").unwrap();
    assert_eq!(body.matches("<w:sectPr>").count(), 3, "{body}");
    assert!(
        body.contains("One</w:t></w:r></w:p>") || body.contains("<w:sectPr><w:headerReference"),
        "{body}"
    );
    assert!(
        body.contains("<w:p><w:pPr><w:spacing"),
        "an empty paragraph closes the table section"
    );
    let rels = read(&bytes, "word/_rels/document.xml.rels").unwrap();
    for target in [
        "styles.xml",
        "settings.xml",
        "footnotes.xml",
        "header1.xml",
        "footer1.xml",
        "media/image1.png",
    ] {
        assert!(rels.contains(target), "{target} missing in {rels}");
    }
    assert!(read(&bytes, "word/_rels/header1.xml.rels")
        .unwrap()
        .contains("media/image1.png"));
    assert!(read(&bytes, "word/media/image1.png").is_some());
    assert!(
        read(&bytes, "word/media/image2.png").is_none(),
        "the same picture is stored once"
    );
    assert!(read(&bytes, "word/footnotes.xml").unwrap().contains("Note"));
    assert!(read(&bytes, "word/settings.xml").unwrap().contains("footnotePr"));
}
