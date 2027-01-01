//! Every public sample (`make corpus`; skipped without it) exports under the parse limits:
//! a DOCX for each, an XLSX for each spreadsheet and database, both valid ZIP packages with
//! their main part (ADR 0078).

use clarisworks::{parse_with, DocumentKind, Limits};
use clarisworks_office::OfficeOptions;
use std::io::Cursor;
use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if !path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        {
            out.push(path);
        }
    }
}

fn has_part(bytes: &[u8], name: &str) -> bool {
    zip::ZipArchive::new(Cursor::new(bytes)).is_ok_and(|mut archive| archive.by_name(name).is_ok())
}

#[test]
fn every_public_file_exports() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/files");
    let mut paths = Vec::new();
    files(&root, &mut paths);
    if paths.is_empty() {
        eprintln!("no corpus (make corpus); skipped");
        return;
    }
    let options = OfficeOptions::default();
    let (mut docx, mut xlsx, mut failures) = (0, 0, Vec::new());
    for path in &paths {
        let Ok(doc) = parse_with(&std::fs::read(path).unwrap(), &Limits::default()) else {
            continue;
        };
        match clarisworks_office::docx(&doc, &options) {
            Ok(bytes) if has_part(&bytes, "word/document.xml") => docx += 1,
            other => failures.push(format!("{} docx: {:?}", path.display(), other.err())),
        }
        if matches!(
            doc.header.kind,
            DocumentKind::Spreadsheet | DocumentKind::Database
        ) {
            match clarisworks_office::xlsx(&doc, &options) {
                Ok((bytes, _)) if has_part(&bytes, "xl/workbook.xml") => xlsx += 1,
                other => failures.push(format!("{} xlsx: {:?}", path.display(), other.err())),
            }
        }
    }
    eprintln!("{docx} DOCX, {xlsx} XLSX from {} files", paths.len());
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(docx > 300, "the public corpus has 365 files");
}
