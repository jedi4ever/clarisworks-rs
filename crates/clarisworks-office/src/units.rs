//! Lengths in the units Office XML uses, from points: twentieths of a point (twips), half
//! points and English Metric Units (12,700 per point), rounded to whole units.

/// Twips (1/20 pt) as text.
#[must_use]
pub fn twips(points: f32) -> String {
    rounded(f64::from(points) * 20.0).to_string()
}

/// Half points (font sizes) as text, at least 1.
#[must_use]
pub fn half_points(points: f32) -> String {
    rounded(f64::from(points) * 2.0).max(1).to_string()
}

/// English Metric Units as text.
#[must_use]
pub fn emu(points: f32) -> String {
    emu_value(points).to_string()
}

/// English Metric Units.
#[must_use]
pub fn emu_value(points: f32) -> i64 {
    rounded(f64::from(points) * 12_700.0)
}

/// `RRGGBB` of a colour.
#[must_use]
pub fn hex(color: clarisworks_render::style::Rgb) -> String {
    format!("{:02X}{:02X}{:02X}", color.red, color.green, color.blue)
}

fn rounded(value: f64) -> i64 {
    if value.is_finite() {
        // Office lengths are far inside i64; the clamp keeps absurd input harmless.
        #[allow(clippy::cast_possible_truncation)]
        let whole = value.round().clamp(-1e15, 1e15) as i64;
        whole
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clarisworks_render::style::Rgb;

    #[test]
    fn converts_points() {
        assert_eq!(twips(72.0), "1440");
        assert_eq!(twips(-36.5), "-730");
        assert_eq!(half_points(12.0), "24");
        assert_eq!(half_points(0.1), "1");
        assert_eq!(emu(1.0), "12700");
        assert_eq!(emu_value(f32::NAN), 0);
    }

    #[test]
    fn writes_colours_as_hex() {
        let color = Rgb {
            red: 255,
            green: 16,
            blue: 0,
        };
        assert_eq!(hex(color), "FF1000");
    }
}
