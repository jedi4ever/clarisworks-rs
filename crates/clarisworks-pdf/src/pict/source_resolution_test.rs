use super::*;

/// An extended version 2 picture whose frame is 2 x 2 points while its source rectangle
/// (the drawing's coordinates, 144 dpi) is 4 x 4: one red `PaintRect` fills the
/// bottom-right quarter of the source rectangle.
fn double_resolution_pict() -> Vec<u8> {
    let mut data = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 2];
    data.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);
    data.extend_from_slice(&[0xff, 0xfe, 0, 0, 0, 0x90, 0, 0, 0, 0x90, 0, 0]);
    data.extend_from_slice(&[0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 0, 0]);
    data.extend_from_slice(&[0x00, 0x1a, 0xff, 0xff, 0, 0, 0, 0]); // RGBFgCol red
    data.extend_from_slice(&[0x00, 0x31, 0, 2, 0, 2, 0, 4, 0, 4]); // PaintRect
    data.extend_from_slice(&[0x00, 0xff]);
    data
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> &[u8] {
    let at = ((y * image.width + x) * 4) as usize;
    &image.pixels[at..at + 4]
}

#[test]
fn decodes_extended_pictures_at_their_source_resolution() {
    let image = decode_pict(&double_resolution_pict()).unwrap();
    assert_eq!((image.width, image.height), (4, 4));
    assert_eq!(&pixel(&image, 3, 3)[..3], &[255, 0, 0]);
    assert_eq!(&pixel(&image, 0, 0)[..3], &[255, 255, 255]);
}
