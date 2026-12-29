use super::*;

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(ToString::to_string).collect()
}

#[test]
fn defaults_are_loopback_and_auto() {
    let options = parse_options(&[]).unwrap();
    assert_eq!(options.host, "127.0.0.1");
    assert_eq!(options.port, 8640);
    assert_eq!(options.encoding, "auto");
    assert!(!options.allow_any_host);
    assert_eq!(options.root, PathBuf::from("."));
}

#[test]
fn reads_every_flag() {
    let args = strings(&[
        "--root",
        "docs",
        "--host",
        "100.64.0.1",
        "--port",
        "0",
        "--encoding",
        "MacRoman",
        "--workers",
        "2",
        "--cache-mb",
        "8",
        "--allow-any-host",
    ]);
    let options = parse_options(&args).unwrap();
    assert_eq!(options.root, PathBuf::from("docs"));
    assert_eq!(options.host, "100.64.0.1");
    assert_eq!(options.port, 0);
    assert_eq!(options.encoding, "mac-roman");
    assert_eq!((options.workers, options.cache_mb), (2, 8));
    assert!(options.allow_any_host);
}

#[test]
fn refuses_bad_values() {
    for args in [
        &["--port", "70000"][..],
        &["--port"],
        &["--encoding", "klingon"],
        &["--workers", "0"],
        &["--bogus"],
        &["file.cwk"],
    ] {
        assert!(parse_options(&strings(args)).is_err(), "{args:?}");
    }
}

#[test]
fn refuses_every_interface_without_the_flag() {
    let root = std::env::temp_dir();
    for host in ["0.0.0.0", "::", "[::]", ""] {
        let mut options = parse_options(&[]).unwrap();
        options.root.clone_from(&root);
        options.host = host.into();
        let refused = check(&options).unwrap_err();
        assert!(refused.contains("--allow-any-host"), "{host}: {refused}");
        options.allow_any_host = true;
        assert!(check(&options).is_ok());
    }
}

#[test]
fn refuses_a_missing_root() {
    let mut options = parse_options(&[]).unwrap();
    options.root = PathBuf::from("/definitely/not/here");
    assert!(check(&options).is_err());
}
