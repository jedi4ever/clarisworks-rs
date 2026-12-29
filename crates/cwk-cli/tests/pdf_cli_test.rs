//! Runs the real `cwk pdf` binary on a synthetic document.

use std::path::PathBuf;
use std::process::Command;

/// An AppleWorks 6 word-processing file with a body text frame holding `text`.
fn document_with_text(text: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0u8; 512];
    bytes[0] = 6;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = 1;
    let mut chunk = text.to_vec();
    chunk.push(0);
    let len = |n: usize| u32::try_from(n).unwrap().to_be_bytes();
    let mut body = vec![0u8; 30];
    body[12] = 1; // zone kind: text (tag offset 20)
    body[15] = 1; // zone id 1: the body
    body[20..24].copy_from_slice(&len(text.len()));
    body[24..26].copy_from_slice(&1u16.to_be_bytes()); // one chunk
    bytes.extend_from_slice(b"DSET");
    bytes.extend_from_slice(&len(body.len()));
    bytes.extend_from_slice(&body);
    for _ in 0..3 {
        bytes.extend_from_slice(&len(0)); // paragraph runs, char runs, tokens
    }
    bytes.extend_from_slice(&len(10));
    bytes.extend_from_slice(&len(0));
    bytes.extend_from_slice(&u16::try_from(chunk.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(&[0; 4]);
    bytes.extend_from_slice(&len(chunk.len()));
    bytes.extend_from_slice(&chunk);
    bytes
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-cli-pdf-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn writes_a_pdf_next_to_the_working_directory_or_to_out() {
    let dir = scratch_dir("out");
    let input = dir.join("Letter.cwk");
    std::fs::write(&input, document_with_text(b"Dear reader")).unwrap();
    let text = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["text", input.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&text.stdout),
        "Dear reader\n",
        "fixture is valid"
    );

    let default = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .current_dir(&dir)
        .args(["pdf", input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        default.status.success(),
        "{}",
        String::from_utf8_lossy(&default.stderr)
    );
    assert!(std::fs::read(dir.join("Letter.pdf"))
        .unwrap()
        .starts_with(b"%PDF-"));

    let out = dir.join("custom.pdf");
    let custom = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["pdf", "--out", out.to_str().unwrap(), input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(custom.status.success());
    assert!(String::from_utf8_lossy(&custom.stdout).contains("1 page"));
    assert!(std::fs::read(&out).unwrap().starts_with(b"%PDF-"));
}

#[test]
fn writes_html_with_the_text_as_text() {
    let dir = scratch_dir("html");
    let input = dir.join("Note <1>.cwk");
    std::fs::write(&input, document_with_text(b"Dear <reader>")).unwrap();
    let default = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .current_dir(&dir)
        .args(["html", input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        default.status.success(),
        "{}",
        String::from_utf8_lossy(&default.stderr)
    );
    assert!(String::from_utf8_lossy(&default.stdout).contains("1 page"));
    let html = std::fs::read_to_string(dir.join("Note <1>.html")).unwrap();
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<title>Note &lt;1&gt;</title>"), "{html}");
    assert!(html.contains(">Dear &lt;reader&gt;</span>"), "{html}");

    let out = dir.join("custom.html");
    let custom = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["html", "--out", out.to_str().unwrap(), input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(custom.status.success());
    assert!(std::fs::read_to_string(&out).unwrap().contains("class=\"page\""));
}
