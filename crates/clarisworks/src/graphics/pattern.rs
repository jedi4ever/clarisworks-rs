//! The 64 default 8×8 fill patterns used by graphic styles. Colours come from the shared
//! default palette ([`crate::palette_color`], `docs/format/styles.md`).
//!
//! Facts (`docs/format/graphics.md`): a pattern byte indexes these patterns (1-based);
//! a set bit paints the object's colour, a clear bit white; the bits of each row go from
//! the left (most significant) to the right. The rows are libmwaw's default pattern list
//! (`ClarisWksStyleManager`, `setDefaultPatternList`), eight rows per pattern packed into
//! one big-endian `u64` (first row in the top byte).

/// The default patterns, pattern 1 first. Pattern 1 means "none" (transparent),
/// pattern 2 is solid.
#[rustfmt::skip]
const DEFAULT_PATTERNS: [u64; 64] = [
    0x0000_0000_0000_0000, 0xffff_ffff_ffff_ffff, 0x7fff_ffff_f7ff_ffff, 0x7fff_f7ff_7fff_f7ff,
    0xffee_ffbb_ffee_ffbb, 0x77dd_77dd_77dd_77dd, 0xaa55_aa55_aa55_aa55, 0x8822_8822_8822_8822,
    0xaa00_aa00_aa00_aa00, 0xaa00_4400_aa00_1100, 0x8800_aa00_8800_aa00, 0x8800_2200_8800_2200,
    0x8000_0800_8000_0800, 0x8800_0000_8800_0000, 0x8000_0000_0800_0000, 0x0000_0000_0000_0001,
    0xeedd_bb77_eedd_bb77, 0x3366_cc99_3366_cc99, 0x1122_4488_1122_4488, 0x8307_0e1c_3870_e0c1,
    0x0306_0c18_3060_c081, 0x0102_0408_1020_4080, 0xffff_0000_0000_0000, 0xff00_0000_0000_0000,
    0x77bb_ddee_77bb_ddee, 0x99cc_6633_99cc_6633, 0x8844_2211_8844_2211, 0xe070_381c_0e07_83c1,
    0xc060_3018_0c06_0381, 0x8040_2010_0804_0201, 0xc0c0_c0c0_c0c0_c0c0, 0x8080_8080_8080_8080,
    0xffaa_ffaa_ffaa_ffaa, 0xe4e4_e4e4_e4e4_e4e4, 0xffff_ff00_00ff_0000, 0xaaaa_aaaa_aaaa_aaaa,
    0xff00_ff00_ff00_ff00, 0xff00_0000_ff00_0000, 0x8888_8888_8888_8888, 0xff80_8080_8080_8080,
    0x4ecf_fce4_273f_f372, 0x6006_36b1_8118_1b63, 0x2004_4002_1080_0801, 0x9060_0609_9060_0609,
    0x8814_2241_8800_aa00, 0x2050_8888_8888_0502, 0xaa00_8000_8800_8000, 0x2040_8000_0804_0200,
    0xf0f0_f0f0_0f0f_0f0f, 0x0077_7777_0077_7777, 0xff88_8888_ff88_8888, 0xaa44_aa11_aa44_aa11,
    0x8244_2810_2844_8201, 0x8080_413e_0808_14e3, 0x8142_2418_1020_4080, 0x40a0_0000_040a_0000,
    0x7789_8f8f_7798_f8f8, 0xf1f8_6cc6_8f1f_3663, 0xbf00_bfbf_b0b0_b0b0, 0xff80_8080_ff08_0808,
    0x1020_54aa_ff02_0408, 0x0008_142a_552a_1408, 0x55a0_4040_550a_0404, 0x8244_3944_8201_0101,
];

/// The eight rows of default pattern `id` (1-based; bit 7 of a row is its left pixel),
/// or `None` for an unknown id.
#[must_use]
pub fn pattern_rows(id: u8) -> Option<[u8; 8]> {
    let index = usize::from(id).checked_sub(1)?;
    DEFAULT_PATTERNS.get(index).map(|bits| bits.to_be_bytes())
}

/// Share of foreground in pattern `id` (1-based), or `None` for an unknown id.
#[must_use]
pub fn pattern_coverage(id: u8) -> Option<f32> {
    let index = usize::from(id).checked_sub(1)?;
    DEFAULT_PATTERNS
        .get(index)
        .map(|bits| f32::from(u8::try_from(bits.count_ones()).unwrap_or(64)) / 64.0)
}

/// True when pattern `id` mixes the colour with white (neither none nor solid).
#[must_use]
pub fn is_two_colour_pattern(id: u8) -> bool {
    pattern_coverage(id).is_some_and(|share| share > 0.0 && share < 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_none_and_solid_patterns() {
        assert_eq!(pattern_coverage(1), Some(0.0));
        assert_eq!(pattern_coverage(2), Some(1.0));
        assert_eq!(pattern_coverage(0), None);
        assert_eq!(pattern_coverage(65), None);
        assert!(!is_two_colour_pattern(1) && !is_two_colour_pattern(2));
        assert!(is_two_colour_pattern(7));
    }

    #[test]
    fn rows_run_top_to_bottom_with_the_left_pixel_in_the_high_bit() {
        // Pattern 7 is the 50 % checkerboard, pattern 23 two solid rows on top.
        assert_eq!(
            pattern_rows(7),
            Some([0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55])
        );
        assert_eq!(pattern_rows(23), Some([0xff, 0xff, 0, 0, 0, 0, 0, 0]));
        assert_eq!(pattern_rows(16), Some([0, 0, 0, 0, 0, 0, 0, 1]));
        assert_eq!(pattern_rows(0), None);
        assert_eq!(pattern_rows(65), None);
    }

    #[test]
    fn coverage_matches_the_counted_foreground_pixels() {
        // The foreground counts the renderer used before the rows were known.
        let counted: [u8; 64] = [
            0, 64, 62, 60, 56, 48, 32, 16, 16, 12, 12, 8, 4, 4, 2, 1, 48, 32, 16, 24, 16, 8, 16, 8, 48, 32,
            16, 24, 16, 8, 16, 8, 48, 32, 32, 32, 32, 16, 16, 15, 40, 24, 8, 16, 14, 14, 8, 6, 32, 36, 28,
            24, 14, 18, 12, 6, 38, 36, 33, 22, 20, 16, 16, 15,
        ];
        for (id, count) in (1..=64).zip(counted) {
            assert_eq!(
                pattern_coverage(id),
                Some(f32::from(count) / 64.0),
                "pattern {id}"
            );
        }
    }
}
