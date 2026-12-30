//! The pixel size of a JPEG stream from its frame header (ITU T.81, B.2.2):
//! markers are walked from `SOI` to the first `SOF` marker.

/// Width and height from the first start-of-frame marker; `None` when the
/// data does not start with `SOI` or no frame header is found.
pub fn jpeg_size(data: &[u8]) -> Option<(u16, u16)> {
    if data.get(..2)? != [0xff, 0xd8] {
        return None;
    }
    let mut at = 2;
    loop {
        if *data.get(at)? != 0xff {
            return None;
        }
        let marker = *data.get(at + 1)?;
        match marker {
            0xff => at += 1, // fill byte
            0x01 | 0xd0..=0xd7 => at += 2,
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let word = |i: usize| Some(u16::from_be_bytes([*data.get(i)?, *data.get(i + 1)?]));
                let (height, width) = (word(at + 5)?, word(at + 7)?);
                return (width > 0 && height > 0).then_some((width, height));
            }
            _ => {
                let len = u16::from_be_bytes([*data.get(at + 2)?, *data.get(at + 3)?]);
                at = at.checked_add(2 + usize::from(len))?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::jpeg_size;

    #[test]
    fn reads_the_frame_header_after_other_segments() {
        let jpeg = [
            0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc2, 0, 11, 8, 0, 3, 0, 5, 1, 1, 0x11, 0,
        ];
        assert_eq!(jpeg_size(&jpeg), Some((5, 3)));
        for len in 0..17 {
            assert_eq!(jpeg_size(&jpeg[..len]), None);
        }
    }

    #[test]
    fn refuses_data_that_is_not_jpeg() {
        assert_eq!(jpeg_size(b"MM\x00\x2a...."), None);
        // A start marker, then a byte that is not a marker.
        assert_eq!(jpeg_size(&[0xff, 0xd8, 0x00, 0xc0]), None);
    }

    #[test]
    fn steps_over_fill_bytes_and_restart_markers() {
        let jpeg = [0xff, 0xd8, 0xff, 0xff, 0xd0, 0xff, 0xc0, 0, 11, 8, 0, 3, 0, 5];
        assert_eq!(jpeg_size(&jpeg), Some((5, 3)));
    }
}
