//! `cwk self-update` against a fake release server on 127.0.0.1 (ADR 0055): a newer release
//! is installed over a copy of the binary, a bad checksum changes nothing, `--check` only
//! reports, and "no release yet" is a clear failure. No real network.
#![cfg(all(unix, feature = "self-update"))]

#[path = "support/fake_release.rs"]
mod fake_release;
#[path = "../src/update/test_archive.rs"]
mod test_archive;

use std::path::PathBuf;
use std::process::{Command, Output};

/// A copy of the built `cwk` in its own folder, so updating it leaves the real one alone.
struct Installed {
    dir: PathBuf,
    exe: PathBuf,
}

impl Installed {
    fn new(name: &str) -> Installed {
        let dir = std::env::temp_dir().join(format!("cwk-self-update-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("cwk");
        std::fs::copy(env!("CARGO_BIN_EXE_cwk"), &exe).unwrap();
        Installed { dir, exe }
    }

    fn run(&self, api: &str, args: &[&str]) -> Output {
        run_retrying(Command::new(&self.exe).args(args).env("CWK_UPDATE_API", api))
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Runs `command`, retrying "text file busy": another test thread forking while this one
/// still had the fresh copy open for writing keeps a write handle alive for a moment.
fn run_retrying(command: &mut Command) -> Output {
    for _ in 0..100 {
        match command.output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            result => return result.unwrap(),
        }
    }
    panic!("{command:?} stayed busy")
}

const NEW_BINARY: &[u8] = b"#!/bin/sh\necho 'cwk 9.9.9 (fake)'\n";

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn installs_a_newer_release_over_the_running_binary() {
    let (base, routes) = fake_release::start();
    fake_release::publish(&base, &routes, "v9.9.9", NEW_BINARY, None);
    let installed = Installed::new("newer");
    let output = installed.run(&base, &["self-update"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = text(&output.stdout);
    assert!(stdout.contains("verified cwk-v9.9.9-"), "{stdout}");
    assert!(stdout.contains("-> 9.9.9"), "{stdout}");
    assert_eq!(std::fs::read(&installed.exe).unwrap(), NEW_BINARY);
    let after = run_retrying(&mut Command::new(&installed.exe));
    assert_eq!(text(&after.stdout), "cwk 9.9.9 (fake)\n");
}

#[test]
fn the_update_alias_and_check_only_report() {
    let (base, routes) = fake_release::start();
    fake_release::publish(&base, &routes, "v9.9.9", NEW_BINARY, None);
    let installed = Installed::new("check");
    let before = std::fs::read(&installed.exe).unwrap();
    let output = installed.run(&base, &["update", "--check"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = text(&output.stdout);
    assert!(stdout.contains("update available:"), "{stdout}");
    assert!(stdout.contains("-> 9.9.9"), "{stdout}");
    assert_eq!(std::fs::read(&installed.exe).unwrap(), before);
}

#[test]
fn the_container_image_is_updated_by_pulling_it() {
    let (base, routes) = fake_release::start();
    fake_release::publish(&base, &routes, "v9.9.9", NEW_BINARY, None);
    let installed = Installed::new("image");
    let before = std::fs::read(&installed.exe).unwrap();
    let image = "ghcr.io/jedi4ever/clarisworks-rs";
    let mut command = Command::new(&installed.exe);
    command.arg("self-update").env("CWK_UPDATE_API", &base);
    let output = run_retrying(command.env("CWK_CONTAINER_IMAGE", image));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!("docker pull {image}:latest")),
        "{stderr}"
    );
    assert_eq!(std::fs::read(&installed.exe).unwrap(), before);
}

#[test]
fn a_checksum_mismatch_changes_nothing() {
    let (base, routes) = fake_release::start();
    let zeros = "0".repeat(64);
    let wrong = ["linux-x86_64", "linux-aarch64", "macos-universal"]
        .map(|p| format!("{zeros}  ./cwk-v9.9.9-{p}.tar.gz\n"))
        .concat();
    fake_release::publish(&base, &routes, "v9.9.9", NEW_BINARY, Some(wrong));
    let installed = Installed::new("mismatch");
    let before = std::fs::read(&installed.exe).unwrap();
    let output = installed.run(&base, &["self-update"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(text(&output.stderr).contains("checksum mismatch"), "{output:?}");
    assert_eq!(std::fs::read(&installed.exe).unwrap(), before);
    let names: Vec<_> = std::fs::read_dir(&installed.dir).unwrap().collect();
    assert_eq!(names.len(), 1, "a temporary file was left behind");
}

#[test]
fn the_same_or_an_older_release_is_up_to_date() {
    let (base, routes) = fake_release::start();
    for tag in [concat!("v", env!("CARGO_PKG_VERSION")), "v0.0.1"] {
        fake_release::publish(&base, &routes, tag, NEW_BINARY, None);
        let installed = Installed::new("same");
        let output = installed.run(&base, &["self-update"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(text(&output.stdout).contains("up to date"), "{output:?}");
    }
}

#[test]
fn no_published_release_is_a_clear_failure() {
    let (base, _routes) = fake_release::start();
    let installed = Installed::new("none");
    let output = installed.run(&base, &["self-update", "--check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        text(&output.stderr).contains("no cwk release has been published yet"),
        "{output:?}"
    );
}

#[test]
fn plain_http_to_another_host_is_refused() {
    let installed = Installed::new("http");
    let output = installed.run("http://example.com", &["self-update", "--check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        text(&output.stderr).contains("refusing a non-HTTPS address"),
        "{output:?}"
    );
}

#[test]
fn unknown_options_are_usage_errors() {
    let installed = Installed::new("usage");
    let output = installed.run("http://127.0.0.1:9", &["self-update", "--force"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        text(&output.stderr).contains("cwk self-update --help"),
        "{output:?}"
    );
}
