//! Pattern coverage used by graphic styles. Colours come from the shared
//! default palette ([`crate::palette_color`], `docs/format/styles.md`).
//!
//! Facts (`docs/format/graphics.md`): a pattern byte indexes the 64 default
//! 8×8 patterns; the share of foreground pixels is counted from libmwaw's
//! default pattern list (`ClarisWksStyleManager`).

/// Foreground pixels (of 64) in each default 8×8 pattern, pattern 1 first.
/// Pattern 1 means "none" (transparent), pattern 2 is solid.
const PATTERN_COVERAGE: [u8; 64] = [
    0, 64, 62, 60, 56, 48, 32, 16, 16, 12, 12, 8, 4, 4, 2, 1, 48, 32, 16, 24, 16, 8, 16, 8, 48, 32, 16, 24,
    16, 8, 16, 8, 48, 32, 32, 32, 32, 16, 16, 15, 40, 24, 8, 16, 14, 14, 8, 6, 32, 36, 28, 24, 14, 18, 12, 6,
    38, 36, 33, 22, 20, 16, 16, 15,
];

/// Share of foreground in pattern `id` (1-based), or `None` for an unknown id.
#[must_use]
pub fn pattern_coverage(id: u8) -> Option<f32> {
    let index = usize::from(id).checked_sub(1)?;
    PATTERN_COVERAGE.get(index).map(|&n| f32::from(n) / 64.0)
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
    }
}
