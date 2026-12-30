//! Tests of `style.rs`.
use super::*;

fn style(flags: u8, zone_type: u8, line_pattern: u8, fill_pattern: u8) -> GraphicStyle {
    let raw = StyleBytes {
        flags,
        zone_type,
        line_width: 0x100,
        line_color: 0,
        fill_color: 0,
        line_pattern,
        fill_pattern,
    };
    GraphicStyle::from_bytes(&raw, Generation::AppleWorks6)
}

#[test]
fn only_two_colour_patterns_have_rows() {
    assert_eq!(style(0, 0, 2, 7).fill_pattern_rows().map(|r| r[0]), Some(0xaa));
    assert_eq!(style(0, 0, 2, 2).fill_pattern_rows(), None, "solid");
    assert_eq!(style(0, 0, 2, 1).fill_pattern_rows(), None, "none");
    assert_eq!(style(0, 0x10, 2, 7).fill_pattern_rows(), None, "gradient id");
    assert_eq!(style(4, 0, 2, 7).fill_pattern_rows(), None, "wallpaper id");
    assert_eq!(style(0, 0, 23, 2).line_pattern_rows().map(|r| r[0]), Some(0xff));
    assert_eq!(style(0, 0, 2, 2).line_pattern_rows(), None);
}

#[test]
fn line_width_is_eight_dot_eight_fixed_point() {
    // Public `Job Application`: hairlines store 0x0004 and print `.016 lw`.
    let mut raw = StyleBytes {
        flags: 0,
        zone_type: 0,
        line_width: 4,
        line_color: 1,
        fill_color: 0,
        line_pattern: 2,
        fill_pattern: 2,
    };
    let hairline = GraphicStyle::from_bytes(&raw, Generation::ClarisWorks5);
    assert!((hairline.line_width - 0.015_625).abs() < 1e-6);
    assert!(hairline.has_line());
    raw.line_width = 0x0400;
    assert_eq!(
        GraphicStyle::from_bytes(&raw, Generation::ClarisWorks5).line_width,
        4.0
    );
}

#[test]
fn wallpapers_paint_their_mean_colour() {
    let paper = style(4, 0, 2, 2);
    assert_eq!(paper.fill_kind, FillKind::Wallpaper);
    assert_eq!(paper.fill_paint(), Some(Rgb { r: 0, g: 0, b: 0xcd }));
    assert_eq!(style(4, 0, 2, 99).fill_paint(), style(4, 0, 2, 99).fill_color);
}

#[test]
fn gradients_and_wallpapers_are_textured_and_unknown_fills_are_not() {
    assert!(style(0, 0x10, 2, 7).has_textured_fill(), "gradient");
    assert!(style(4, 0, 2, 7).has_textured_fill(), "wallpaper");
    let unknown = style(8, 0, 2, 7);
    assert!(
        matches!(unknown.fill_kind, FillKind::Unknown(_)),
        "{:?}",
        unknown.fill_kind
    );
    assert!(!unknown.has_textured_fill());
}
