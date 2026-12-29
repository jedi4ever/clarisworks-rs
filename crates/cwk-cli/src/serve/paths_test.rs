use super::*;
use crate::serve::test_root::TestRoot;

#[test]
fn finds_files_inside_the_root() {
    let root = TestRoot::new("inside");
    root.file("a/letter.cwk", b"x");
    let found = resolve_inside(root.path(), "a/letter.cwk").unwrap();
    assert_eq!(found, root.path().join("a/letter.cwk"));
}

#[test]
fn refuses_traversal_and_odd_segments() {
    let root = TestRoot::new("traversal");
    root.file("a/letter.cwk", b"x");
    root.outside_file("secret.cwk", b"s");
    for relative in [
        "",
        "../secret.cwk",
        "a/../a/letter.cwk",
        "./a/letter.cwk",
        "a//letter.cwk",
        "/etc/passwd",
        "a\\letter.cwk",
        "a/letter.cwk\0",
        "a",
        "a/missing.cwk",
    ] {
        assert_eq!(resolve_inside(root.path(), relative), None, "{relative:?}");
    }
}

#[test]
fn refuses_encoded_traversal_after_decoding() {
    let root = TestRoot::new("encoded");
    root.outside_file("secret.cwk", b"s");
    for query in [
        "p=%2e%2e%2fsecret.cwk",
        "p=..%2Fsecret.cwk",
        "p=%2E%2E/secret.cwk",
    ] {
        let params = query_params(query);
        assert_eq!(params["p"], "../secret.cwk");
        assert_eq!(resolve_inside(root.path(), &params["p"]), None);
    }
    assert!(query_params("p=%zz").is_empty());
    assert!(query_params("p=%c3%28").is_empty(), "invalid UTF-8 is dropped");
}

#[cfg(unix)]
#[test]
fn refuses_symlinks_that_leave_the_root() {
    let root = TestRoot::new("symlinks");
    root.file("real.cwk", b"x");
    let secret = root.outside_file("secret.cwk", b"s");
    std::os::unix::fs::symlink(&secret, root.path().join("escape.cwk")).unwrap();
    std::os::unix::fs::symlink(secret.parent().unwrap(), root.path().join("out")).unwrap();
    std::os::unix::fs::symlink(root.path().join("real.cwk"), root.path().join("alias.cwk")).unwrap();
    assert_eq!(resolve_inside(root.path(), "escape.cwk"), None);
    assert_eq!(resolve_inside(root.path(), "out/secret.cwk"), None);
    let alias = resolve_inside(root.path(), "alias.cwk").unwrap();
    assert_eq!(alias, root.path().join("real.cwk"));
}

#[test]
fn query_parameters_decode_and_first_wins() {
    let params = query_params("p=My+Letter%20%C3%A9.cwk&tab=text&tab=pdf&flag");
    assert_eq!(params["p"], "My Letter \u{e9}.cwk");
    assert_eq!(params["tab"], "text");
    assert_eq!(params["flag"], "");
}

#[test]
fn encoding_round_trips() {
    let text = "dir/My Letter & <co> \u{e9}.cwk";
    assert_eq!(percent_decode(&percent_encode(text)).unwrap(), text);
    assert_eq!(percent_encode("a b/c"), "a%20b%2Fc");
}
