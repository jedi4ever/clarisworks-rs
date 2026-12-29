use super::*;

/// An extended version 2 picture: frame `width` x `height` at 72 dpi, source rectangle
/// `source` (top, left, bottom, right) at the native resolution.
fn extended(width: i16, height: i16, source: [i16; 4]) -> Vec<u8> {
    let mut data = vec![0, 0];
    for v in [0i16, 0, height, width] {
        data.extend_from_slice(&v.to_be_bytes());
    }
    data.extend_from_slice(&VERSION_2);
    data.extend_from_slice(&[0xff, 0xfe, 0, 0, 0, 0x90, 0, 0, 0, 0x90, 0, 0]);
    for v in source {
        data.extend_from_slice(&v.to_be_bytes());
    }
    data.extend_from_slice(&[0, 0, 0, 0, 0x00, 0xff]);
    data
}

#[test]
fn reads_the_source_rectangle() {
    let data = extended(10, 20, [0, 0, 40, 20]);
    let frame = source_frame(&data).unwrap();
    assert_eq!((frame.top, frame.left, frame.bottom, frame.right), (0, 0, 40, 20));
}

#[test]
fn ignores_plain_version_2_headers() {
    let mut data = extended(10, 20, [0, 0, 40, 20]);
    data[16..18].copy_from_slice(&[0xff, 0xff]);
    assert_eq!(source_frame(&data), None);
}

#[test]
fn moves_the_frame_to_the_source_rectangle() {
    let data = extended(10, 20, [0, 0, 40, 20]);
    let patched = at_source_resolution(&data, 10_000);
    assert_eq!(&patched[2..10], &[0, 0, 0, 0, 0, 40, 0, 20]);
    assert_eq!(&patched[10..], &data[10..]);
}

#[test]
fn keeps_pictures_over_the_pixel_cap() {
    let data = extended(10, 20, [0, 0, 400, 200]);
    assert!(matches!(at_source_resolution(&data, 1000), Cow::Borrowed(_)));
}

#[test]
fn keeps_empty_source_rectangles() {
    let data = extended(10, 20, [0, 0, 0, 20]);
    assert!(matches!(at_source_resolution(&data, 10_000), Cow::Borrowed(_)));
}

#[test]
fn truncation_never_panics() {
    let data = extended(10, 20, [0, 0, 40, 20]);
    for len in 0..data.len() {
        let _ = at_source_resolution(&data[..len], 10_000);
    }
}
