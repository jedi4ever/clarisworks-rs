mod support;

use clarisworks::{parse, GradientShape, Rgb};
use support::gradients::{gradient_list, gradient_record};
use support::styles::{document_start, style_zone_and_end_table, tagged_list, PageSpec};
use support::{text_frame, TextFrameSpec};

fn styled_file(generation: u8, lists: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = document_start(&PageSpec::letter(generation));
    bytes.extend_from_slice(&text_frame(&TextFrameSpec::main(generation, vec![b"One\0"])));
    let at = bytes.len();
    bytes.extend_from_slice(&style_zone_and_end_table(generation, at, lists));
    bytes
}

fn lists_with_gradient() -> Vec<Vec<u8>> {
    let custom = gradient_record(&[[0x33, 0x99, 0xff], [0x99, 0xcc, 0xff]], 0, 270, 0xfaab, [0; 4]);
    vec![
        tagged_list(*b"NAME", 36, &[b"\0\0\x07Default"]),
        gradient_list(&[&custom]),
    ]
}

#[test]
fn reads_the_documents_own_gradients_after_the_built_in_ones() {
    for generation in [5u8, 6] {
        let doc = parse(&styled_file(generation, &lists_with_gradient())).unwrap();
        assert_eq!(doc.gradients.len(), 1, "v{generation}");
        let custom = doc.gradient(32).unwrap();
        assert_eq!(custom.shape, GradientShape::Linear);
        assert_eq!(custom.angle, 270);
        assert_eq!(
            custom.colors[0],
            Rgb {
                r: 0x33,
                g: 0x99,
                b: 0xff
            }
        );
        assert!((custom.focus - 0.979).abs() < 0.01);
        assert!(doc.gradient(33).is_none());
    }
}

#[test]
fn built_in_gradients_need_no_list() {
    let doc = parse(&styled_file(
        6,
        &[tagged_list(*b"NAME", 36, &[b"\0\0\x07Default"])],
    ))
    .unwrap();
    assert_eq!(doc.gradients.len(), 0);
    let corner = doc.gradient(30).unwrap();
    assert_eq!(corner.shape, GradientShape::Rectangular);
    assert_eq!(corner.colors.len(), 2);
    let (x, y) = corner.centre_point();
    assert!((x - 0.94).abs() < 1e-3 && (y - 0.06).abs() < 1e-3);
    assert_eq!(doc.gradient(24).unwrap().colors[1], Rgb { r: 0xdd, g: 0, b: 0 });
}

#[test]
fn truncating_a_file_with_gradients_never_panics() {
    let bytes = styled_file(6, &lists_with_gradient());
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
