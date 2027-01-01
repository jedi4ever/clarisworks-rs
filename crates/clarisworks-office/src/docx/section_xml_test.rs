use super::*;
use crate::docx::model::{PageSpec, Piece};

#[test]
fn landscape_page_with_margins_columns_and_running_references() {
    let section = Section {
        page: PageSpec {
            width: 792.0,
            height: 612.0,
            left: 36.0,
            ..PageSpec::default()
        },
        columns: vec![(0.0, 200.0), (236.0, 200.0)],
        new_page: true,
        ..Section::default()
    };
    let xml = section_properties(&section, Some("rId7"), Some("rId8"));
    assert!(
        xml.starts_with("<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rId7\"/>"),
        "{xml}"
    );
    assert!(xml.contains("<w:type w:val=\"nextPage\"/>"), "{xml}");
    assert!(
        xml.contains("<w:pgSz w:w=\"15840\" w:h=\"12240\" w:orient=\"landscape\"/>"),
        "{xml}"
    );
    assert!(xml.contains("w:left=\"720\""), "{xml}");
    assert!(
        xml.contains("<w:cols w:num=\"2\" w:equalWidth=\"0\"><w:col w:w=\"4000\" w:space=\"720\"/>"),
        "{xml}"
    );
    let single = section_properties(&Section::default(), None, None);
    assert!(
        single.contains("<w:type w:val=\"continuous\"/>") && single.contains("<w:cols w:space=\"720\"/>")
    );
    assert!(!single.contains("landscape"));
}

#[test]
fn header_part_and_footnotes_with_their_marks() {
    let mut context = PartContext::new(Vec::new(), 1);
    let xml = running_part("w:hdr", &[], &mut context);
    assert!(xml.contains("<w:hdr ") && xml.contains("<w:p/>"), "{xml}");
    let note = vec![
        Para {
            runs: vec![Piece::Text("Note text".into(), TextStyle::default())],
            ..Para::default()
        },
        Para::default(),
    ];
    let xml = footnotes_part(&[note, Vec::new()], &mut context);
    assert!(xml.contains("w:type=\"separator\" w:id=\"-1\""), "{xml}");
    assert!(xml.contains("<w:footnote w:id=\"1\">"), "{xml}");
    assert!(xml.contains("</w:pPr><w:r><w:rPr>"), "{xml}");
    assert!(xml.contains("<w:footnoteRef/></w:r><w:r>"), "{xml}");
    assert!(
        xml.contains("<w:footnote w:id=\"2\"><w:p/></w:footnote>"),
        "{xml}"
    );
}

#[test]
fn inserting_runs_into_a_paragraph_without_properties() {
    assert_eq!(
        insert_after_properties("<w:p></w:p>", "<w:r/>"),
        "<w:p><w:r/></w:p>"
    );
}

#[test]
fn a_title_page_section_says_so_after_its_columns() {
    let section = Section {
        title_page: true,
        ..Section::default()
    };
    let xml = section_properties(&section, None, Some("rId8"));
    assert!(
        xml.ends_with("<w:cols w:space=\"720\"/><w:titlePg/></w:sectPr>"),
        "{xml}"
    );
    assert!(!section_properties(&Section::default(), None, None).contains("titlePg"));
}
