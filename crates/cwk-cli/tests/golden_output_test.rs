//! `cwk svg` and `cwk images` must write byte for byte what they wrote before. The committed
//! files in `tests/golden/` were written by the CLI before its writers moved into
//! `clarisworks-render` (ADR 0037), the SVG page again when `cwk svg` became a writer of the
//! laid-out pages (ADR 0049); regenerate them only for an intended output change:
//! `CWK_BLESS_FIXTURES=1 cargo test -p cwk-cli --test golden_output_test`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn fixed(value: f32) -> [u8; 4] {
    #[allow(clippy::cast_possible_truncation)] // test values are small
    let raw = (value * 256.0) as i32;
    raw.to_be_bytes()
}

/// A ClarisWorks 5 object record: type, bounds (top, left, bottom, right), style.
fn object(type_id: u8, bounds: [f32; 4], style: [u8; 8]) -> Vec<u8> {
    let mut out = vec![type_id, 0, 0, 0];
    for value in bounds {
        out.extend_from_slice(&fixed(value));
    }
    out.extend_from_slice(&style);
    out.resize(46, 0);
    out
}

/// A ClarisWorks 5 drawing whose zone 1 holds `objects`.
fn drawing(objects: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![0u8; 600];
    bytes[0] = 5;
    bytes[4..8].copy_from_slice(b"BOBO");
    let size = u32::try_from(12 + 72 + objects.len() * 46).unwrap();
    bytes.extend_from_slice(b"DSET");
    bytes.extend_from_slice(&size.to_be_bytes());
    let count = u16::try_from(objects.len()).unwrap();
    for v in [count, 0xffff, 0, 46, 72, 1] {
        bytes.extend_from_slice(&v.to_be_bytes());
    }
    let mut header = vec![0u8; 72];
    header[3] = 1; // zone id 1
    bytes.extend_from_slice(&header);
    for o in objects {
        bytes.extend_from_slice(o);
    }
    bytes
}

/// A ClarisWorks 5 document whose only content is one embedded 4x3 picture with a gradient.
fn document_with_picture() -> Vec<u8> {
    let (width, height) = (4u32, 3u32);
    let rgba: Vec<u8> = (0..width * height)
        .flat_map(|i| [u8::try_from(i * 20).unwrap(), 0, 200, 255])
        .collect();
    let options = oxideav_pict::EncodeOptions::default();
    let file = oxideav_pict::encode_rgba8(width, height, &rgba, &options).unwrap();
    let pict = &file[512..];
    let mut bytes = vec![0u8; 600];
    bytes[0] = 5;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes.extend_from_slice(&u32::try_from(pict.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(pict);
    bytes
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-golden-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `cwk <args> --out <dir>/out <dir>/<input>` and returns its stdout with `dir` removed.
fn run(dir: &Path, command: &str, input: &str, bytes: &[u8]) -> String {
    let path = dir.join(input);
    std::fs::write(&path, bytes).unwrap();
    let out = dir.join("out");
    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args([command, "--out", out.to_str().unwrap(), path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .unwrap()
        .replace(out.to_str().unwrap(), "OUT")
}

/// Compares `built` with `tests/golden/<name>` (or writes it when blessing).
fn check(name: &str, built: &[u8]) {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("tests/golden")
            .join(name);
    if std::env::var_os("CWK_BLESS_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, built).unwrap();
    }
    let committed = std::fs::read(&path).unwrap();
    assert!(
        committed == built,
        "{name} changed: output is no longer byte-identical"
    );
}

#[test]
fn svg_pages_are_byte_identical_to_the_golden_files() {
    let dir = scratch_dir("svg");
    let objects = [
        object(3, [10.0, 20.0, 50.0, 80.0], [1, 0, 1, 0, 0, 2, 0, 2]),
        object(5, [0.0, 0.0, 20.0, 40.0], [2, 0, 3, 4, 5, 2, 0, 2]),
        object(2, [60.0, 10.0, 90.0, 70.0], [1, 0, 2, 0, 0, 2, 0, 2]),
        object(4, [100.0, 100.0, 140.0, 180.0], [1, 0, 1, 0, 0, 2, 0, 2]),
    ];
    let stdout = run(&dir, "svg", "Shapes.cwk", &drawing(&objects));
    check("svg.stdout", stdout.as_bytes());
    check(
        "Shapes-page-1.svg",
        &std::fs::read(dir.join("out/Shapes-page-1.svg")).unwrap(),
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn picture_png_is_byte_identical_to_the_golden_file() {
    let dir = scratch_dir("images");
    let stdout = run(&dir, "images", "Flyer.cwk", &document_with_picture());
    check("images.stdout", stdout.as_bytes());
    check(
        "Flyer-picture-1.png",
        &std::fs::read(dir.join("out/Flyer-picture-1.png")).unwrap(),
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
