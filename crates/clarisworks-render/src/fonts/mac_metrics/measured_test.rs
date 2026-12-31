use super::{measured_face, parse, MacFont, TABLE_BYTES};

#[test]
fn the_bundled_table_loads_and_holds_measured_values() {
    let parsed = parse(TABLE_BYTES).expect("measured.bin validates");
    assert!(parsed.len() >= 256, "{} entries", parsed.len());
    // Measured on AppleWorks 6's prints (docs/format/text-measure.md).
    for (font, size, bold, italic, ascent, height, samples) in [
        (
            MacFont::TimesNewRoman,
            12,
            false,
            false,
            11,
            15,
            [('A', 9.0), ('a', 5.0)],
        ),
        (MacFont::Arial, 12, true, false, 11, 14, [('A', 8.0), ('a', 7.0)]),
        (MacFont::Times, 12, false, false, 9, 12, [('A', 8.0), ('a', 5.0)]),
        (
            MacFont::TimesNewRoman,
            12,
            false,
            false,
            11,
            15,
            [('p', 7.0), ('t', 4.0)],
        ),
    ] {
        let face = measured_face(font, size, bold, italic).expect("measured");
        assert_eq!((face.ascent, face.height), (ascent, height), "{font:?} {size}");
        for (ch, points) in samples {
            assert_eq!(face.advance(ch), Some(points), "{font:?} {size} {ch}");
        }
        let line = face.line_metrics();
        assert_eq!(line.ascent + line.descent + line.leading, f32::from(height));
    }
}

#[test]
fn unmeasured_sizes_and_characters_are_none() {
    assert_eq!(measured_face(MacFont::TimesNewRoman, 99, false, false), None);
    assert_eq!(measured_face(MacFont::TimesNewRoman, 300, false, false), None);
    let face = measured_face(MacFont::TimesNewRoman, 12, false, false).unwrap();
    assert_eq!(face.advance('\u{65e5}'), None, "not Mac Roman");
    assert_eq!(face.advance('\t'), None, "below the first code");
    assert!(face.advance('é').is_some(), "Mac Roman 0x8E");
}

#[test]
fn a_malformed_table_is_rejected() {
    assert!(parse(b"").is_none());
    assert!(parse(b"CWKM\x02\x20\x01\x00\x00\x00").is_none(), "version");
    // One font, one entry with one code, then a stray byte.
    let mut bytes = b"CWKM\x01\x41\x01\x01\x05Arial\x01\x00".to_vec();
    bytes.extend([0, 12, 0, 11, 14, 8]);
    let table = parse(Box::leak(bytes.clone().into_boxed_slice())).expect("valid");
    assert_eq!(table.len(), 1);
    bytes.push(0);
    assert!(
        parse(Box::leak(bytes.into_boxed_slice())).is_none(),
        "trailing byte"
    );
}

#[test]
fn a_missing_font_measures_as_geneva_without_touching_genevas_own_runs() {
    // ADR 0074: Geneva's advances, measured with the metrics generator, stand in for fonts the
    // Mac lacks; Geneva's own runs keep the rounded outline widths below 36 points (ADR 0046).
    let missing = measured_face(MacFont::MissingGeneva, 12, false, false).expect("measured");
    assert_eq!((missing.ascent, missing.height), (12, 16));
    assert_eq!(missing.advance('A'), Some(9.0));
    assert!(measured_face(MacFont::Geneva, 12, false, false).is_none());
    let line = MacFont::MissingGeneva.line_metrics(14).expect("Geneva's rule");
    assert_eq!(line.ascent + line.descent + line.leading, 18.0);
}
