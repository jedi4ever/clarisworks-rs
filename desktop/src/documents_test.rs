use super::*;

fn scratch(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-desktop-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn granted_files_are_listed_once_and_read_once() {
    let docs = OpenedDocuments::default();
    let path = scratch("letter.cwk", b"\x06\x07\0\0BOBO");
    assert!(docs.grant(&path));
    let listed = docs.take();
    assert_eq!(
        listed,
        [OpenedDocument {
            id: 1,
            name: "letter.cwk".into()
        }]
    );
    assert_eq!(docs.take(), []);
    assert!(docs.has_unread());
    assert_eq!(docs.read(1).unwrap(), b"\x06\x07\0\0BOBO");
    assert!(!docs.has_unread());
    assert!(docs.read(1).unwrap_err().contains("no open request 1"));
}

#[test]
fn unknown_ids_folders_and_missing_files_are_refused() {
    let docs = OpenedDocuments::default();
    assert!(docs.read(7).is_err());
    assert!(!docs.grant(&std::env::temp_dir()));
    assert!(!docs.grant(Path::new("/no/such/file.cwk")));
    assert_eq!(docs.take(), []);
}

#[test]
fn ids_are_not_reused() {
    let docs = OpenedDocuments::default();
    let path = scratch("sheet.cws", b"x");
    assert!(docs.grant(&path));
    assert!(docs.grant(&path));
    let ids: Vec<u32> = docs.take().into_iter().map(|d| d.id).collect();
    assert_eq!(ids, [1, 2]);
}
