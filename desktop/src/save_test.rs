use super::*;

#[test]
fn names_lose_folders_and_forbidden_characters() {
    assert_eq!(safe_file_name("Letter.pdf"), "Letter.pdf");
    assert_eq!(safe_file_name("../../etc/passwd"), "passwd");
    assert_eq!(safe_file_name("C:\\Windows\\evil.dll"), "evil.dll");
    assert_eq!(safe_file_name("a<b>c:d|e?f*g\"h.csv"), "a_b_c_d_e_f_g_h.csv");
    assert_eq!(safe_file_name("tab\there\n.txt"), "tab_here_.txt");
    assert_eq!(safe_file_name(".hidden"), "hidden");
    assert_eq!(safe_file_name("trailing. . "), "trailing");
    assert_eq!(safe_file_name(""), "document");
    assert_eq!(safe_file_name("..."), "document");
    assert_eq!(safe_file_name("Brief für Zoë.md"), "Brief für Zoë.md");
}

#[test]
fn long_names_keep_their_extension() {
    let name = safe_file_name(&format!("{}.pdf", "x".repeat(300)));
    assert_eq!(name.chars().count(), MAX_NAME_CHARS);
    assert!(name.ends_with("xx.pdf"));
    let no_ext = safe_file_name(&"y".repeat(300));
    assert_eq!(no_ext.chars().count(), MAX_NAME_CHARS);
}

#[test]
fn filters_for_what_the_viewer_writes() {
    assert_eq!(filter_for("a.PDF"), Some(("PDF document", "pdf")));
    assert_eq!(filter_for("a-sheet3.csv"), Some(("CSV table", "csv")));
    assert_eq!(filter_for("picture 2.jpg"), Some(("JPEG picture", "jpg")));
    assert_eq!(filter_for("a.exe"), None);
    assert_eq!(filter_for("noext"), None);
}

#[test]
fn decodes_encode_uri_component() {
    assert_eq!(
        decode_component("Brief%20f%C3%BCr%20Zo%C3%AB.md").as_deref(),
        Some("Brief für Zoë.md")
    );
    assert_eq!(decode_component("plain.txt").as_deref(), Some("plain.txt"));
    assert_eq!(decode_component("bad%2"), None);
    assert_eq!(decode_component("bad%zz"), None);
    assert_eq!(decode_component("%FF"), None);
}

#[test]
fn writes_files_not_folders() {
    let dir = std::env::temp_dir().join(format!("cwk-desktop-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("out.csv");
    write_chosen(&file, b"a,b\n").unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"a,b\n");
    assert!(write_chosen(&dir, b"x").unwrap_err().contains("is a folder"));
}
