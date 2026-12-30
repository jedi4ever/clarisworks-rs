//! Where the running `cwk` lives and how it is swapped for the new one: a temporary file
//! next to it, made executable, then renamed over it (atomic on one file system). Copies a
//! package manager owns are left alone.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Folders a package manager owns: `(where, matches at the start only, how to update)`.
const OWNERS: [(&str, bool, &str); 8] = [
    ("/opt/homebrew/", true, "brew upgrade"),
    ("/usr/local/Cellar/", true, "brew upgrade"),
    ("/home/linuxbrew/", true, "brew upgrade"),
    ("/nix/store/", true, "your Nix configuration"),
    ("/snap/", true, "snap refresh"),
    ("/usr/bin/", true, "your system's package manager"),
    ("/usr/sbin/", true, "your system's package manager"),
    (
        "/.cargo/bin/",
        false,
        "cargo install --locked --force --git https://github.com/jedi4ever/clarisworks-rs cwk-cli",
    ),
];

/// Why we won't replace a binary at `path`, when a package manager owns it.
pub fn managed_by(path: &Path) -> Option<String> {
    let text = path.to_string_lossy().replace('\\', "/");
    OWNERS
        .iter()
        .find(|(dir, at_start, _)| {
            if *at_start {
                text.starts_with(dir)
            } else {
                text.contains(dir)
            }
        })
        .map(|(_, _, how)| {
            format!(
                "{} looks installed by a package manager; update it with {how}",
                path.display()
            )
        })
}

/// Set by the container image (`Dockerfile`, ADR 0058) to the image's name: its read-only
/// `cwk` is updated by pulling a newer image, not in place.
pub const IMAGE_VARIABLE: &str = "CWK_CONTAINER_IMAGE";

/// Why we won't replace the binary of the container image `image` (from [`IMAGE_VARIABLE`]).
pub fn container_image(image: Option<&str>) -> Option<String> {
    image.filter(|name| !name.is_empty()).map(|name| {
        format!("this cwk runs in the container image {name}; update it with docker pull {name}:latest")
    })
}

/// Writes `binary` over `target` atomically; on Windows the running file is moved aside.
pub fn replace(target: &Path, binary: &[u8]) -> Result<(), String> {
    let dir = target.parent().ok_or("the binary has no folder")?;
    let name = target.file_name().ok_or("the binary has no file name")?;
    let temp = dir.join(format!(
        ".{}.update-{}",
        name.to_string_lossy(),
        std::process::id()
    ));
    let result = write_executable(&temp, binary).and_then(|()| swap(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|e| {
        let hint = if e.kind() == std::io::ErrorKind::PermissionDenied {
            " (no write access to that folder: reinstall with scripts/install.sh, or run as its owner)"
        } else {
            ""
        };
        format!("cannot replace {}: {e}{hint}", target.display())
    })
}

fn write_executable(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn swap(temp: &Path, target: &Path) -> std::io::Result<()> {
    fs::rename(temp, target)
}

/// Windows cannot overwrite a running .exe but can rename it: move it to `cwk.exe.old`
/// (removed by the next update), then put the new one in its place.
#[cfg(windows)]
fn swap(temp: &Path, target: &Path) -> std::io::Result<()> {
    let old = old_path(target);
    let _ = fs::remove_file(&old);
    fs::rename(target, &old)?;
    fs::rename(temp, target).inspect_err(|_| {
        let _ = fs::rename(&old, target);
    })
}

/// Where Windows keeps the replaced binary.
#[cfg_attr(not(windows), allow(dead_code))] // Only the Windows swap uses it.
pub fn old_path(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(".old");
    PathBuf::from(name)
}

#[cfg(test)]
#[path = "replace_test.rs"]
mod tests;
