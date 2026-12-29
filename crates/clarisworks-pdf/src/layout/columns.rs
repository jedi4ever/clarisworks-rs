//! Section columns fitted into the content area.

/// The columns, scaled down to fit `width` when they are wider; one full-width column when
/// there are none or they are degenerate.
pub(super) fn fit_columns(columns: &[(f32, f32)], width: f32) -> Vec<(f32, f32)> {
    let right = columns.iter().map(|&(left, w)| left + w).fold(0.0, f32::max);
    let valid = columns
        .iter()
        .all(|&(left, w)| left >= 0.0 && w > 0.0 && left.is_finite());
    if columns.is_empty() || !valid || !right.is_finite() || right <= 0.0 {
        return vec![(0.0, width)];
    }
    let scale = if right > width { width / right } else { 1.0 };
    columns
        .iter()
        .map(|&(left, w)| (left * scale, w * scale))
        .collect()
}
