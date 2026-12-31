//! IEEE 754 80-bit extended numbers (the Macintosh SANE `extended` type),
//! used for spreadsheet and database numbers. Kept as the ten stored bytes
//! plus the nearest `f64`.

/// Size of a stored extended number.
pub const EXTENDED_LEN: usize = 10;

const EXPONENT_BIAS: i32 = 16383;
const MANTISSA_BITS: i32 = 63;

/// Converts ten big-endian bytes (sign + 15-bit exponent, 64-bit mantissa
/// with an explicit integer bit) to `f64`. An unnormal number (integer bit
/// clear) has its plain value, mantissa × 2^(exponent − 16383 − 63), as SANE
/// reads it: generation 1–4 databases store dates and times that way. `None`
/// for infinities, NaNs and values outside the `f64` range.
pub fn extended_to_f64(bytes: &[u8]) -> Option<f64> {
    let bytes: &[u8; EXTENDED_LEN] = bytes.get(..EXTENDED_LEN)?.try_into().ok()?;
    let negative = bytes[0] & 0x80 != 0;
    let exponent = i32::from(u16::from_be_bytes([bytes[0] & 0x7f, bytes[1]]));
    let mantissa = u64::from_be_bytes(bytes[2..].try_into().ok()?);
    if exponent == 0x7fff {
        return None;
    }
    if mantissa == 0 {
        return Some(if negative { -0.0 } else { 0.0 });
    }
    // A 64-bit mantissa rounds to the nearest 53-bit f64, as intended.
    #[allow(clippy::cast_precision_loss)]
    let magnitude = scale(mantissa as f64, exponent - EXPONENT_BIAS - MANTISSA_BITS);
    let value = if negative { -magnitude } else { magnitude };
    (value.is_finite() && (value != 0.0)).then_some(value)
}

/// `value * 2^power`, in steps small enough for `powi` to stay finite.
fn scale(mut value: f64, mut power: i32) -> f64 {
    while power != 0 {
        let step = power.clamp(-1000, 1000);
        value *= 2f64.powi(step);
        power -= step;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::extended_to_f64;

    #[test]
    fn decodes_integers_fractions_and_signs() {
        let two_hundred = [0x40, 0x06, 0xc8, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(extended_to_f64(&two_hundred), Some(200.0));
        let minus_one = [0xbf, 0xff, 0x80, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(extended_to_f64(&minus_one), Some(-1.0));
        let half = [0x3f, 0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(extended_to_f64(&half), Some(0.5));
        assert_eq!(extended_to_f64(&[0; 10]), Some(0.0));
    }

    #[test]
    fn rejects_non_finite_and_short_input() {
        assert_eq!(extended_to_f64(&[0x7f, 0xff, 0x80, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(extended_to_f64(&[0x7f, 0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(extended_to_f64(&[0x40, 0x06]), None);
    }

    #[test]
    fn unnormal_numbers_have_their_plain_value() {
        // The integer bit clear: still mantissa * 2^(exponent - bias - 63), as SANE reads it.
        assert_eq!(
            extended_to_f64(&[0x40, 0x06, 0x48, 0, 0, 0, 0, 0, 0, 0]),
            Some(72.0)
        );
        // Generation 1-4 database dates: days * 2^17 under exponent 0x402d.
        let date = [0x40, 0x2d, 0, 0, 0, 0x01, 0x1d, 0x5a, 0, 0];
        assert_eq!(extended_to_f64(&date), Some(36_525.0));
        let time = [0x40, 0x2d, 0, 0, 0, 0, 0, 0, 0x40, 0];
        assert_eq!(extended_to_f64(&time), Some(0.125));
        // A zero mantissa under any exponent is zero.
        assert_eq!(extended_to_f64(&[0x40, 0x2d, 0, 0, 0, 0, 0, 0, 0, 0]), Some(0.0));
    }
}
