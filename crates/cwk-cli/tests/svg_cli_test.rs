//! Runs the real `cwk svg` binary on a synthetic drawing.

use std::path::PathBuf;
use std::process::Command;

fn fixed(value: f32) -> [u8; 4] {
    #[allow(clippy::cast_possible_truncation)]
    let raw = (value * 256.0) as i32;
    raw.to_be_bytes()
}

/// A ClarisWorks 5 object record: type, style, bounds (top, left, bottom, right).
fn object(type_id: u8, bounds: [f32; 4]) -> Vec<u8> {
    let mut out = vec![type_id, 0, 0, 0];
    for value in bounds {
        out.extend_from_slice(&fixed(value));
    }
    out.extend_from_slice(&[1, 0, 1, 0, 0, 2, 0, 2]); // 1 pt black line, white solid fill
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

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn writes_one_svg_per_page_with_the_shapes() {
    let dir = scratch_dir("svg");
    let input = dir.join("Shapes.cwk");
    let objects = [
        object(3, [10.0, 20.0, 50.0, 80.0]),
        object(5, [0.0, 0.0, 20.0, 40.0]),
    ];
    std::fs::write(&input, drawing(&objects)).unwrap();
    let out = dir.join("svg");
    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["svg", "--out", out.to_str().unwrap(), input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let svg = std::fs::read_to_string(out.join("Shapes-page-1.svg")).unwrap();
    assert!(
        // Pen 1 hangs half a point up and left of the whole-point edge (ADR 0077).
        svg.contains("<rect x=\"55.5\" y=\"45.5\" width=\"60\" height=\"40\""),
        "{svg}"
    );
    assert!(
        svg.contains("<ellipse cx=\"55.5\" cy=\"45.5\" rx=\"20\" ry=\"10\""),
        "{svg}"
    );
    assert!(svg.contains("stroke=\"#000000\""));
}
