//! Runs the real `cwk docx` and `cwk xlsx` binaries on a synthetic document.

use std::path::PathBuf;
use std::process::Command;

/// An AppleWorks 6 word-processing file with a body text frame holding `text` (as in
/// `pdf_cli_test.rs`).
fn document_with_text(text: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0u8; 512];
    bytes[0] = 6;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = 1;
    let mut chunk = text.to_vec();
    chunk.push(0);
    let len = |n: usize| u32::try_from(n).unwrap().to_be_bytes();
    let mut body = vec![0u8; 30];
    body[12] = 1;
    body[15] = 1;
    body[20..24].copy_from_slice(&len(text.len()));
    body[24..26].copy_from_slice(&1u16.to_be_bytes());
    bytes.extend_from_slice(b"DSET");
    bytes.extend_from_slice(&len(body.len()));
    bytes.extend_from_slice(&body);
    for _ in 0..3 {
        bytes.extend_from_slice(&len(0));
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
    let dir = std::env::temp_dir().join(format!("cwk-cli-office-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn docx_writes_the_stem_or_out_and_is_reproducible_with_cwk_now() {
    let dir = scratch_dir("docx");
    let input = dir.join("Letter.cwk");
    std::fs::write(&input, document_with_text(b"Dear reader")).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cwk"))
            .current_dir(&dir)
            .env("CWK_NOW", "2026-07-03T09:05:00")
            .args(args)
            .output()
            .unwrap()
    };
    let default = run(&["docx", input.to_str().unwrap()]);
    assert!(
        default.status.success(),
        "{}",
        String::from_utf8_lossy(&default.stderr)
    );
    assert!(String::from_utf8_lossy(&default.stdout).starts_with("wrote Letter.docx ("));
    let first = std::fs::read(dir.join("Letter.docx")).unwrap();
    assert!(first.starts_with(b"PK"));
    let out = dir.join("again.docx");
    assert!(
        run(&["docx", "--out", out.to_str().unwrap(), input.to_str().unwrap()])
            .status
            .success()
    );
    assert_eq!(first, std::fs::read(&out).unwrap(), "same CWK_NOW, same bytes");
    let xlsx = run(&["xlsx", input.to_str().unwrap()]);
    assert_eq!(xlsx.status.code(), Some(1), "no tables in a letter");
    assert!(String::from_utf8_lossy(&xlsx.stderr).contains("no spreadsheet or database"));
    let help = run(&["docx", "--help"]);
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: cwk docx"));
}
