use super::MacFont;

fn sum(font: MacFont, size: u16) -> [f32; 3] {
    let m = font.line_metrics(size).expect("a classic family");
    [m.ascent, m.descent, m.leading]
}

#[test]
fn reproduces_the_published_get_font_info_values() {
    // Mac OS 9.0 GetFontInfo samples: [ascent, descent, leading].
    for (font, size, expected) in [
        (MacFont::Chicago, 9, [9.0, 2.0, 1.0]),
        (MacFont::Chicago, 47, [47.0, 12.0, 4.0]),
        (MacFont::NewYork, 9, [10.0, 2.0, 0.0]),
        (MacFont::NewYork, 15, [15.0, 4.0, 1.0]),
        (MacFont::Geneva, 10, [10.0, 2.0, 1.0]),
        (MacFont::Geneva, 12, [12.0, 3.0, 1.0]),
        (MacFont::Geneva, 47, [47.0, 12.0, 4.0]),
        (MacFont::Monaco, 9, [9.0, 2.0, 0.0]),
        (MacFont::Monaco, 12, [12.0, 3.0, 1.0]),
        (MacFont::Palatino, 10, [9.0, 3.0, 0.0]),
        (MacFont::Palatino, 15, [12.0, 4.0, 0.0]),
        (MacFont::Palatino, 47, [39.0, 13.0, 0.0]),
        (MacFont::Times, 9, [8.0, 2.0, 1.0]),
        (MacFont::Times, 12, [9.0, 3.0, 0.0]),
        (MacFont::Times, 20, [15.0, 5.0, 0.0]),
        (MacFont::Times, 47, [35.0, 12.0, 0.0]),
        (MacFont::Helvetica, 9, [8.0, 2.0, 1.0]),
        (MacFont::Helvetica, 15, [12.0, 3.0, 0.0]),
        (MacFont::Helvetica, 47, [36.0, 11.0, 0.0]),
        (MacFont::Courier, 12, [9.0, 3.0, 0.0]),
        (MacFont::Courier, 20, [15.0, 5.0, 0.0]),
        (MacFont::Symbol, 9, [10.0, 3.0, 0.0]),
        (MacFont::Symbol, 12, [8.0, 4.0, 0.0]),
        (MacFont::Symbol, 20, [14.0, 6.0, 0.0]),
    ] {
        assert_eq!(sum(font, size), expected, "{font:?} {size}");
    }
    assert_eq!(sum(MacFont::Times, 0), sum(MacFont::Times, 12), "size 0 is 12");
    let huge = MacFont::Geneva.line_metrics(u16::MAX).unwrap();
    assert!(huge.ascent.is_finite() && huge.ascent > 0.0);
    assert_eq!(MacFont::Arial.line_metrics(12), None, "TrueType: no rule");
}

#[test]
fn only_exact_family_names_are_mac_fonts() {
    for (name, font) in [
        ("Times", Some(MacFont::Times)),
        ("New York", Some(MacFont::NewYork)),
        ("GENEVA", Some(MacFont::Geneva)),
        ("Helvetica", Some(MacFont::Helvetica)),
        ("Times New Roman", Some(MacFont::TimesNewRoman)),
        ("Arial", Some(MacFont::Arial)),
        ("Trebuchet MS", Some(MacFont::TrebuchetMs)),
        ("Arial Narrow", None),
        ("Helvetica Neue", None),
        ("", None),
    ] {
        assert_eq!(MacFont::from_name(name), font, "{name}");
    }
    assert!(MacFont::Times.is_classic() && !MacFont::TimesNewRoman.is_classic());
}
