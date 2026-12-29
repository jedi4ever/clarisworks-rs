//! Runs the real `cwk images` binary on a synthetic document.

use std::path::PathBuf;
use std::process::Command;

/// PICT data as ClarisWorks stores it: the encoder writes a PICT *file*,
/// so its 512-byte file header is dropped.
fn red_pict(width: u32, height: u32) -> Vec<u8> {
    let rgba = [200u8, 0, 0, 255].repeat((width * height) as usize);
    let file =
        oxideav_pict::encode_rgba8(width, height, &rgba, &oxideav_pict::EncodeOptions::default()).unwrap();
    file[512..].to_vec()
}

/// A ClarisWorks 5 drawing whose only content is one embedded picture.
fn document_with_picture(pict: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0u8; 600];
    bytes[0] = 5;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes.extend_from_slice(&u32::try_from(pict.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(pict);
    bytes
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn extracts_pictures_as_png_into_the_output_directory() {
    let dir = scratch_dir("png");
    let input = dir.join("Flyer.cwk");
    std::fs::write(&input, document_with_picture(&red_pict(4, 3))).unwrap();
    let out = dir.join("pictures");

    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["images", "--out", out.to_str().unwrap(), input.to_str().unwrap()])
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(stdout.contains("Flyer-picture-1.png (4x3"), "{stdout}");
    let png = std::fs::read(out.join("Flyer-picture-1.png")).unwrap();
    assert_eq!(&png[..4], b"\x89PNG");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn says_so_when_there_are_no_pictures() {
    let dir = scratch_dir("none");
    let input = dir.join("Empty.cwk");
    std::fs::write(&input, document_with_picture(&[])).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["images", input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("no pictures"));
    std::fs::remove_dir_all(&dir).unwrap();
}
