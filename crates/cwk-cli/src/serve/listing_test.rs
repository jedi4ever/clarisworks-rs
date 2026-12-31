use super::*;
use crate::serve::test_root::TestRoot;

fn claris(kind: u8) -> Vec<u8> {
    let mut bytes = vec![0u8; 512];
    bytes[0] = 6;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = kind;
    bytes
}

fn paths(catalogue: &Catalogue) -> Vec<String> {
    catalogue
        .documents()
        .into_iter()
        .map(|entry| entry.path)
        .collect()
}

#[test]
fn lists_documents_by_extension_and_by_header() {
    let root = TestRoot::new("listing");
    root.file("b/Letter.CWK", &claris(1));
    root.file("a/No Extension", &claris(2));
    root.file("a/notes.txt", b"plain text, not listed");
    root.file("a/Plain", b"no header here");
    root.file("broken.cwd", b"short");
    root.file(".hidden.cwk", &claris(1));
    root.file(".git/x.cwk", &claris(1));
    let catalogue = Catalogue::new(root.path().to_path_buf());
    assert_eq!(
        paths(&catalogue),
        ["a/No Extension", "b/Letter.CWK", "broken.cwd"]
    );
    let labels: Vec<String> = catalogue.documents().into_iter().map(|e| e.label).collect();
    assert!(
        labels[0].contains("AppleWorks6") && labels[0].contains("Spreadsheet"),
        "{labels:?}"
    );
    assert_eq!(labels[2], "no ClarisWorks header");
}

#[test]
fn document_lookup_follows_the_same_rules() {
    let root = TestRoot::new("lookup");
    root.file("a/No Extension", &claris(1));
    root.file("a/Plain", b"nothing");
    root.file(".secret/x.cwk", &claris(1));
    let catalogue = Catalogue::new(root.path().to_path_buf());
    assert!(catalogue.document("a/No Extension").is_some());
    assert!(catalogue.document("a/Plain").is_none());
    assert!(catalogue.document(".secret/x.cwk").is_none());
    assert!(catalogue.document("../x.cwk").is_none());
}

#[cfg(unix)]
#[test]
fn symlinks_out_of_the_root_are_not_listed() {
    let root = TestRoot::new("listing-links");
    let secret = root.outside_file("secret.cwk", &claris(1));
    std::os::unix::fs::symlink(&secret, root.path().join("escape.cwk")).unwrap();
    std::os::unix::fs::symlink(secret.parent().unwrap(), root.path().join("outdir")).unwrap();
    root.file("in.cwk", &claris(1));
    std::os::unix::fs::symlink(root.path().join("in.cwk"), root.path().join("alias.cwk")).unwrap();
    let catalogue = Catalogue::new(root.path().to_path_buf());
    assert_eq!(paths(&catalogue), ["alias.cwk", "in.cwk"]);
}

#[test]
fn probes_are_refreshed_when_the_file_changes() {
    let root = TestRoot::new("listing-probe");
    let path = root.file("Doc", b"nothing yet");
    let catalogue = Catalogue::new(root.path().to_path_buf());
    assert_eq!(paths(&catalogue).len(), 0);
    std::fs::write(&path, claris(1)).unwrap();
    assert_eq!(paths(&catalogue), ["Doc"]);
}

#[test]
fn a_clip_art_library_is_listed_by_its_header() {
    let root = TestRoot::new("library");
    let mut library = vec![0u8; 512];
    library[0] = 5;
    library[4..8].copy_from_slice(b"CWLi");
    root.file("Clip Art/Animals", &library);
    let catalogue = Catalogue::new(root.path().to_path_buf());
    let entries = catalogue.documents();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].label, "ClarisWorks5 \u{b7} clip-art library");
}
