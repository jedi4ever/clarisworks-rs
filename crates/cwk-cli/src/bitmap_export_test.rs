use super::*;

fn bitmap(width: u32, height: u32) -> Bitmap {
    Bitmap {
        offset: 0x80,
        zone_id: 3,
        width,
        height,
        bits_per_pixel: 8,
        row_bytes: width as usize,
        palette: vec![[0x10, 0x20, 0x30]; 256],
        pixels: vec![0; (width * height) as usize],
    }
}

fn postscript() -> PostScript {
    PostScript {
        offset: 0x100,
        data: b"%!PS-Adobe-2.0 EPSF-1.2\r%%BoundingBox: 0 0 10 20\r".to_vec(),
    }
}

fn scratch_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cwk-{name}-{}", std::process::id()))
}

#[test]
fn encodes_rgba_as_png() {
    let png = rgba_png(2, 1, &[1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert!(rgba_png(2, 2, &[0; 4]).is_err());
}

#[test]
fn writes_bitmaps_as_numbered_pngs_and_eps_as_is() {
    let dir = scratch_dir("bitmaps");
    let written = export_bitmaps(&[bitmap(4, 3), bitmap(5, 5)], &[postscript()], "doc", &dir).unwrap();
    let names: Vec<_> = written.iter().map(|w| w.file_name.as_str()).collect();
    assert_eq!(names, ["doc-bitmap-1.png", "doc-bitmap-2.png", "doc-eps-1.eps"]);
    assert_eq!(written[0].note, "4x3, 8 bits per pixel, zone 3 at 0x80");
    assert_eq!(written[2].note, "EPS, bounding box 0 0 10 20, at 0x100");
    let eps = std::fs::read(dir.join("doc-eps-1.eps")).unwrap();
    assert_eq!(eps, postscript().data);
    std::fs::remove_dir_all(&dir).unwrap();
}
