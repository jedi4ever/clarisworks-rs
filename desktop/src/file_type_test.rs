use super::*;

#[test]
fn extensions_in_any_case() {
    assert!(has_document_extension(Path::new("a/Letter.cwk")));
    assert!(has_document_extension(Path::new("SHEET.CWS")));
    assert!(has_document_extension(Path::new("x.cwd")));
    assert!(!has_document_extension(Path::new("x.cwk.txt")));
    assert!(!has_document_extension(Path::new("Balance Sheet")));
}

#[test]
fn bobo_at_offset_four() {
    assert!(has_bobo_signature(&[6, 7, 0, 0, b'B', b'O', b'B', b'O']));
    assert!(!has_bobo_signature(b"\0\0\0\0BOB"));
    assert!(!has_bobo_signature(&[0; 8]));
}

#[test]
fn arguments_skip_options_and_read_file_urls() {
    let args = ["-psn_0_4711", "--verbose", "", "letter.cwk", "/tmp/My%20Doc"].map(OsString::from);
    assert_eq!(
        paths_from_args(args),
        [PathBuf::from("letter.cwk"), PathBuf::from("/tmp/My%20Doc")]
    );
    #[cfg(unix)]
    assert_eq!(
        paths_from_args([OsString::from("file:///tmp/My%20Doc.cwk")]),
        [PathBuf::from("/tmp/My Doc.cwk")]
    );
}

fn read(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect(name)
}

#[test]
fn bundle_registers_the_same_extensions_and_type_codes() {
    let conf: serde_json::Value = serde_json::from_str(&read("tauri.conf.json")).unwrap();
    let ext = &conf["bundle"]["fileAssociations"][0]["ext"];
    assert_eq!(ext, &serde_json::json!(DOCUMENT_EXTENSIONS));
    let plist = read("Info.plist");
    for code in MAC_TYPE_CODES.iter().chain(DOCUMENT_EXTENSIONS.iter()) {
        assert!(
            plist.contains(&format!("<string>{code}</string>")),
            "Info.plist lacks {code}"
        );
    }
    assert!(plist.contains(&format!("<string>{CREATOR}</string>")));
    let mime = read("linux/cwk-desktop-mime.xml");
    for e in DOCUMENT_EXTENSIONS {
        assert!(
            mime.contains(&format!("pattern=\"*.{e}\"")),
            "mime file lacks .{e}"
        );
    }
    assert!(mime.contains(
        conf["bundle"]["fileAssociations"][0]["mimeType"]
            .as_str()
            .unwrap()
    ));
}
