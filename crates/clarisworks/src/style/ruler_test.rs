use super::*;

/// A ruler record: alignment/spacing word, three indents, then the bytes
/// that follow (spacing, unknown, tab count, tabs), padded to the size.
fn record(generation: Generation, word: u16, indents: [i16; 3], rest: &[u8]) -> Vec<u8> {
    let mut out = if ruler_size(generation) == 108 {
        vec![0xff; 12]
    } else {
        vec![]
    };
    out.extend_from_slice(&[0, 1]);
    out.extend_from_slice(&word.to_be_bytes());
    for indent in indents {
        out.extend_from_slice(&indent.to_be_bytes());
    }
    out.extend_from_slice(rest);
    out.resize(ruler_size(generation), 0);
    out
}

#[test]
fn reads_a_v1_hanging_indent_with_a_tab() {
    let bytes = record(
        Generation::ClarisWorks1,
        0,
        [-15, 15, 72],
        &[0, 1, 0, 18, 0, b'.'],
    );
    let ruler = parse_ruler(&bytes, Generation::ClarisWorks1).unwrap();
    assert_eq!(
        (ruler.first_line_indent, ruler.left_indent, ruler.right_indent),
        (-15.0, 15.0, 72.0)
    );
    assert_eq!(ruler.alignment, Alignment::Left);
    assert_eq!(ruler.line_spacing, Some(LineSpacing::Proportional(1.0)));
    assert_eq!(ruler.tabs.len(), 1);
    assert_eq!((ruler.tabs[0].position, ruler.tabs[0].leader), (18.0, None));
    assert_eq!(ruler.tabs[0].decimal_char, b'.');
}

#[test]
fn v1_line_spacing_in_points() {
    let bytes = record(Generation::ClarisWorks1, 0x2000 | 0x0e, [0; 3], &[]);
    let ruler = parse_ruler(&bytes, Generation::ClarisWorks1).unwrap();
    assert_eq!(ruler.line_spacing, Some(LineSpacing::Points(14.0)));
}

#[test]
fn reads_v5_justified_point_spacing_and_space_after() {
    let word = 0xc000 | (0x14 << 3) | 2;
    let bytes = record(Generation::ClarisWorks5, word, [0, 0, 0], &[0, 0, 9, 0, 0, 0]);
    let ruler = parse_ruler(&bytes, Generation::ClarisWorks5).unwrap();
    assert_eq!(ruler.alignment, Alignment::Justify);
    assert_eq!(ruler.line_spacing, Some(LineSpacing::Points(20.0)));
    assert_eq!((ruler.space_before, ruler.space_after), (0.0, 9.0));
}

#[test]
fn v6_alignment_sits_one_bit_lower() {
    let bytes = record(Generation::AppleWorks6, 0x4000 | (1 << 3), [0; 3], &[]);
    let ruler = parse_ruler(&bytes, Generation::AppleWorks6).unwrap();
    assert_eq!(ruler.alignment, Alignment::Right);
    assert_eq!(ruler.line_spacing, Some(LineSpacing::Proportional(1.5)));
}

#[test]
fn every_length_unit_stores_points() {
    // AppleWorks 6 saved "0.5 in" as 36 with unit 1 and "2 pi" as 24 with unit 6 (ADR 0057).
    for (unit, points) in [(1u16, 36u16), (2, 20), (6, 24)] {
        let bytes = record(Generation::AppleWorks6, (points << 3) | unit, [0; 3], &[]);
        let ruler = parse_ruler(&bytes, Generation::AppleWorks6).unwrap();
        assert_eq!(ruler.line_spacing, Some(LineSpacing::Points(f32::from(points))));
    }
}

#[test]
fn unknown_spacing_units_and_oversized_tab_counts_are_not_guessed() {
    let bytes = record(Generation::ClarisWorks2To3, 7, [0; 3], &[0, 0, 0, 0, 0xff, 0xff]);
    let ruler = parse_ruler(&bytes, Generation::ClarisWorks2To3).unwrap();
    assert_eq!(ruler.line_spacing, None);
    assert_eq!(ruler.tabs.len(), 0);
}

#[test]
fn reads_tab_alignment_and_leaders_per_generation() {
    for (generation, flags) in [
        (Generation::ClarisWorks4, 0xc2u8),
        (Generation::AppleWorks6, 0x62),
    ] {
        let bytes = record(generation, 0, [0; 3], &[0, 0, 0, 0, 0, 1, 0, 90, flags, 0]);
        let tab = parse_ruler(&bytes, generation).unwrap().tabs[0];
        assert_eq!(
            (tab.position, tab.alignment, tab.leader),
            (90.0, TabAlignment::Decimal, Some(b'-'))
        );
    }
}

#[test]
fn rejects_records_of_the_wrong_size() {
    let bytes = record(Generation::ClarisWorks5, 0, [0; 3], &[]);
    assert!(parse_ruler(&bytes[..107], Generation::ClarisWorks5).is_none());
    assert!(parse_ruler(&bytes, Generation::ClarisWorks1).is_none());
}
