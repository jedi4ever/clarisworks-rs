//! Runs the real `cwk info` binary on synthetic documents with and without
//! page setup.

use std::process::Command;

/// A ClarisWorks 5 file: header, `DocHeader` (Letter, margins 72/54/36/18),
/// a print record, its three blocks, the `DocInfo` and a `DSET` tag.
fn document_with_page_setup() -> Vec<u8> {
    document_with_page(792, 612)
}

/// As [`document_with_page_setup`], with another `DocHeader` page size (the print record
/// stays US Letter).
fn document_with_page(height: u16, width: u16) -> Vec<u8> {
    let mut bytes = vec![5, 7, 0xe1, 0, b'B', b'O', b'B', b'O'];
    bytes.resize(20, 0);
    for word in [1u16, 0, 0, 0, 0, height, width, 72, 54, 36, 18] {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    bytes.resize(0x200, 0);
    bytes.extend_from_slice(&[0, 0, 0, 0x78]);
    let record = bytes.len();
    for word in [3u16, 0, 72, 72, 0, 0, 734, 576, 0xffee, 0xffee, 774, 594] {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    bytes.resize(record + 0x78 + 12, 0);
    let doc_info = bytes.len();
    bytes.resize(doc_info + 372, 0);
    bytes[doc_info + 31] = 1;
    bytes[doc_info + 33] = 1;
    bytes.extend_from_slice(b"DSET");
    bytes.resize(bytes.len() + 64, 0);
    bytes
}

fn info(name: &str, bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("cwk-info-{name}-{}.cwk", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["info", path.to_str().unwrap()])
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(result.status.success());
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn prints_page_size_margins_fonts_and_rulers() {
    let out = info("page", &document_with_page_setup());
    assert!(
        out.contains("page: 612 x 792 pt, margins top 72 left 54 bottom 36 right 18"),
        "{out}"
    );
    assert!(
        out.contains("header: none, footer: none, pages: 1 across x 1 down"),
        "{out}"
    );
    assert!(out.contains("fonts: 0\n") && out.contains("rulers: 0\n"), "{out}");
    assert!(!out.contains("printed on"), "same paper: {out}");
}

#[test]
fn names_the_print_record_paper_when_the_doc_header_differs() {
    let out = info("a4", &document_with_page(842, 595));
    assert!(out.contains("page: 595 x 842 pt, margins"), "{out}");
    assert!(
        out.contains("  printed on: 612 x 792 pt (print record)\n"),
        "{out}"
    );
}

#[test]
fn says_when_the_page_setup_is_unknown() {
    let mut bytes = vec![5, 7, 0xe1, 0, b'B', b'O', b'B', b'O'];
    bytes.resize(400, 0);
    assert!(info("bare", &bytes).contains("page: unknown\n"));
}

#[test]
fn prints_the_document_summary() {
    let mut bytes = vec![5, 7, 0xe1, 0, b'B', b'O', b'B', b'O'];
    bytes.resize(0x158, 0);
    for field in [&b"Budget"[..], b"", b"", b"Ann", b"", b"money"] {
        if field.is_empty() {
            bytes.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            let len = u8::try_from(field.len()).unwrap();
            bytes.extend_from_slice(&(u32::from(len) + 1).to_be_bytes());
            bytes.push(len);
            bytes.extend_from_slice(field);
        }
    }
    bytes.resize(0x400, 0);
    let out = info("summary", &bytes);
    assert!(
        out.contains("summary:\n  title: Budget\n  author: Ann\n  keywords: money\n"),
        "{out}"
    );
}

#[test]
fn says_when_there_is_no_summary() {
    let mut bytes = vec![5, 7, 0xe1, 0, b'B', b'O', b'B', b'O'];
    bytes.resize(400, 0);
    assert!(info("nosummary", &bytes).contains("summary: none\n"));
}
