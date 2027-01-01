use super::*;
use crate::docx::model::CoreProperties;
use crate::docx::props_xml::{app, core};

#[test]
fn content_types_list_defaults_overrides_and_properties() {
    let xml = content_types(&[("/word/document.xml".into(), "document.main")]);
    assert!(
        xml.contains("Extension=\"png\" ContentType=\"image/png\""),
        "{xml}"
    );
    assert!(xml.contains(
        "PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\""
    ));
    assert!(xml.contains("/docProps/core.xml") && xml.contains("/docProps/app.xml"));
}

#[test]
fn core_properties_leave_out_empty_fields_and_a_missing_date() {
    let mut properties = CoreProperties {
        title: "Letter & co".into(),
        ..CoreProperties::default()
    };
    let xml = core(&properties);
    assert!(xml.contains("<dc:title>Letter &amp; co</dc:title>"), "{xml}");
    assert!(
        !xml.contains("dc:creator") && !xml.contains("dcterms:created"),
        "{xml}"
    );
    properties.created = Some("2026-07-03T09:05:00Z".into());
    properties.creator = "A".into();
    let xml = core(&properties);
    assert!(
        xml.contains("<dcterms:modified xsi:type=\"dcterms:W3CDTF\">2026-07-03T09:05:00Z"),
        "{xml}"
    );
    assert!(xml.contains("<dc:creator>A</dc:creator>"));
}

#[test]
fn settings_carry_the_tab_interval_and_note_separators() {
    let xml = settings(36.0, true);
    assert!(xml.contains("<w:defaultTabStop w:val=\"720\"/>"), "{xml}");
    assert!(xml.contains("<w:footnote w:id=\"-1\"/>"), "{xml}");
    assert!(!settings(36.0, false).contains("footnotePr"));
}

#[test]
fn styles_rels_and_app() {
    assert!(styles().contains("<w:widowControl w:val=\"0\"/>"));
    assert!(package_rels().contains("Target=\"word/document.xml\""));
    assert!(app().contains("clarisworks-rs"));
}
