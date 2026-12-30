use super::*;

/// A fresh empty folder under the system temp dir.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-replace-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn replaces_the_file_and_leaves_no_temp_behind() {
    let dir = temp_dir("ok");
    let target = dir.join("cwk");
    fs::write(&target, b"old").unwrap();
    replace(&target, b"new binary").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"new binary");
    let names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["cwk"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&target).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_read_only_folder_keeps_the_old_binary() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("ro");
    let target = dir.join("cwk");
    fs::write(&target, b"old").unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let writable = fs::write(dir.join("probe"), b"").is_ok(); // root ignores the mode
    let result = replace(&target, b"new");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    if !writable {
        let message = result.unwrap_err();
        assert!(message.contains("cannot replace"), "{message}");
        assert_eq!(fs::read(&target).unwrap(), b"old");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn package_manager_copies_are_refused() {
    for path in [
        "/opt/homebrew/bin/cwk",
        "/usr/local/Cellar/cwk/0.1.0/bin/cwk",
        "/home/linuxbrew/.linuxbrew/bin/cwk",
        "/nix/store/abc-cwk/bin/cwk",
        "/usr/bin/cwk",
        "/home/me/.cargo/bin/cwk",
    ] {
        assert!(managed_by(Path::new(path)).is_some(), "{path}");
    }
    for path in [
        "/home/me/.local/bin/cwk",
        "/usr/local/bin/cwk",
        "/tmp/x/usr/bin/cwk",
    ] {
        assert!(managed_by(Path::new(path)).is_none(), "{path}");
    }
    let hint = managed_by(Path::new("/opt/homebrew/bin/cwk")).unwrap();
    assert!(hint.contains("brew upgrade"), "{hint}");
}

#[test]
fn a_container_image_is_pulled_not_replaced() {
    assert_eq!(container_image(None), None);
    assert_eq!(container_image(Some("")), None);
    let hint = container_image(Some("ghcr.io/x/y")).unwrap();
    assert!(hint.contains("docker pull ghcr.io/x/y:latest"), "{hint}");
}

#[test]
fn the_windows_backup_sits_next_to_the_binary() {
    assert_eq!(
        old_path(Path::new("C:/tools/cwk.exe")),
        Path::new("C:/tools/cwk.exe.old")
    );
}
