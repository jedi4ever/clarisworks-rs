use super::*;

fn runs(text: &str, style: &TextStyle) -> String {
    let mut xml = Xml::fragment();
    text_runs(&mut xml, text, style);
    xml.finish()
}

#[test]
fn plain_text_names_the_font_and_size() {
    let xml = runs("Hello", &TextStyle::default());
    assert!(xml.contains("w:ascii=\"Times New Roman\""), "{xml}");
    assert!(xml.contains("<w:sz w:val=\"24\"/>"), "{xml}");
    assert!(
        xml.ends_with("<w:t xml:space=\"preserve\">Hello</w:t></w:r>"),
        "{xml}"
    );
    assert!(!xml.contains("w:color"), "black is the default: {xml}");
}

#[test]
fn faces_colour_spacing_width_and_rise_map_to_run_properties() {
    let style = TextStyle {
        family: FontFamily::Sans,
        bold: true,
        italic: true,
        underline: true,
        double_underline: true,
        strike_through: true,
        outline: true,
        shadow: true,
        letter_spacing: 1.0,
        width: 0.82,
        rise: -3.0,
        color: Rgb {
            red: 0,
            green: 0,
            blue: 255,
        },
        ..TextStyle::default()
    };
    let xml = runs("x", &style);
    for part in [
        "w:ascii=\"Arial\"",
        "<w:b/>",
        "<w:i/>",
        "<w:strike/>",
        "<w:outline/>",
        "<w:shadow/>",
        "<w:color w:val=\"0000FF\"/>",
        "<w:spacing w:val=\"20\"/>",
        "<w:w w:val=\"82\"/>",
        "<w:position w:val=\"-6\"/>",
        "<w:u w:val=\"double\"/>",
    ] {
        assert!(xml.contains(part), "{part} missing in {xml}");
    }
}

#[test]
fn tabs_and_line_feeds_become_elements() {
    let xml = runs("a\tb\nc", &TextStyle::default());
    assert!(
        xml.contains("<w:t xml:space=\"preserve\">a</w:t><w:tab/><w:t xml:space=\"preserve\">b</w:t><w:br/>"),
        "{xml}"
    );
}

#[test]
fn fields_and_note_references() {
    let style = TextStyle {
        family: FontFamily::Mono,
        rise: 4.0,
        ..TextStyle::default()
    };
    let mut xml = Xml::fragment();
    field_run(&mut xml, FieldKind::Page, &style);
    field_run(&mut xml, FieldKind::Pages, &style);
    note_reference(&mut xml, 3, &style);
    let xml = xml.finish();
    assert!(xml.contains("w:instr=\" PAGE \""), "{xml}");
    assert!(xml.contains("w:instr=\" NUMPAGES \""), "{xml}");
    assert!(xml.contains("<w:footnoteReference w:id=\"3\"/>"), "{xml}");
    assert_eq!(
        xml.matches("w:position").count(),
        2,
        "the note mark drops the rise: {xml}"
    );
    assert!(xml.contains("Courier New"));
}
