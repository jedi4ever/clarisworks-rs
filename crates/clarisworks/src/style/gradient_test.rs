use super::*;

fn record(count: u8, shape: u8) -> Vec<u8> {
    let mut out = vec![0u8; 40];
    out[0..6].copy_from_slice(&[0xff, 0xff, 0x66, 0x66, 0, 0]);
    out[6..12].copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0, 0]);
    out[24] = count;
    out[25] = shape;
    out[26..28].copy_from_slice(&90i16.to_be_bytes());
    out[28..32].copy_from_slice(&0x8000i32.to_be_bytes());
    out[32..40].copy_from_slice(&[0, 0, 0, 88, 0, 12, 0, 100]);
    out
}

#[test]
fn reads_colours_shape_angle_focus_and_centre() {
    let gradient = parse_gradient(&record(2, 2)).unwrap();
    assert_eq!(gradient.shape, GradientShape::Rectangular);
    assert_eq!(
        gradient.colors,
        vec![
            Rgb {
                r: 0xff,
                g: 0x66,
                b: 0
            },
            Rgb {
                r: 0xff,
                g: 0xff,
                b: 0
            }
        ]
    );
    assert_eq!((gradient.angle, gradient.focus), (90, 0.5));
    assert_eq!(gradient.centre, [0, 88, 12, 100]);
}

#[test]
fn rejects_unknown_shapes_and_colour_counts() {
    assert!(parse_gradient(&record(2, 3)).is_none());
    assert!(parse_gradient(&record(1, 0)).is_none());
    assert!(parse_gradient(&record(5, 0)).is_none());
}

#[test]
fn truncated_records_are_skipped() {
    let full = record(2, 0);
    for len in 0..full.len() {
        assert!(parse_gradient(&full[..len]).is_none());
    }
}

#[test]
fn shape_one_is_radial() {
    assert_eq!(
        parse_gradient(&record(2, 1)).unwrap().shape,
        GradientShape::Radial
    );
}
