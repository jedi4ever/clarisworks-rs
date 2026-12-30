//! Takes the `cwk` binary out of a release archive (`cwk-<tag>-<platform>/cwk` in a gzip
//! ustar file). Sizes come from the archive, so each is capped before anything is allocated.

use std::io::Read;

/// The largest binary or uncompressed archive we accept (the release binary is ~16 MB).
pub const MAX_BYTES: u64 = 256 * 1024 * 1024;

/// The bytes of the regular file named `cwk` (in any one top-level folder).
pub fn extract_cwk(archive: &[u8]) -> Result<Vec<u8>, String> {
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(archive)
        .take(MAX_BYTES + 1)
        .read_to_end(&mut tar)
        .map_err(|e| format!("release archive: {e}"))?;
    if tar.len() as u64 > MAX_BYTES {
        return Err("release archive is too large".into());
    }
    let mut offset = 0usize;
    while let Some(header) = tar.get(offset..offset + 512) {
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let size =
            usize::try_from(octal(&header[124..136])?).map_err(|_| "release archive: bad entry size")?;
        let start = offset + 512;
        let body = tar
            .get(start..start.saturating_add(size))
            .ok_or("release archive is truncated")?;
        let kind = header[156];
        if (kind == b'0' || kind == 0) && is_cwk(&entry_name(header)) {
            return Ok(body.to_vec());
        }
        offset = start + size.div_ceil(512) * 512;
    }
    Err("release archive holds no cwk binary".into())
}

/// `prefix/name` from a ustar header.
fn entry_name(header: &[u8]) -> String {
    let field = |bytes: &[u8]| {
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).into_owned()
    };
    let name = field(&header[0..100]);
    let prefix = if &header[257..262] == b"ustar" {
        field(&header[345..500])
    } else {
        String::new()
    };
    if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    }
}

/// `cwk` itself or `<folder>/cwk`; nothing deeper and no `..`.
fn is_cwk(name: &str) -> bool {
    let name = name.strip_prefix("./").unwrap_or(name);
    match name.split_once('/') {
        None => name == "cwk",
        Some((folder, rest)) => rest == "cwk" && !folder.is_empty() && folder != "..",
    }
}

fn octal(field: &[u8]) -> Result<u64, String> {
    let text: String = field
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| char::from(b))
        .collect();
    let text = text.trim();
    if text.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(text, 8).map_err(|_| "release archive: bad octal field".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::test_archive::tar_gz;

    #[test]
    fn finds_the_binary_among_the_licences() {
        let archive = tar_gz(&[
            ("cwk-v0.2.0-linux-x86_64/README.md", b"readme", 0o644),
            ("cwk-v0.2.0-linux-x86_64/cwk", b"\x7fELF binary", 0o755),
            ("cwk-v0.2.0-linux-x86_64/LICENSE", b"MIT", 0o644),
        ]);
        assert_eq!(extract_cwk(&archive).unwrap(), b"\x7fELF binary");
    }

    #[test]
    fn refuses_archives_without_it() {
        let nested = tar_gz(&[("a/b/cwk", b"x", 0o755), ("../cwk", b"y", 0o755)]);
        assert!(extract_cwk(&nested).unwrap_err().contains("no cwk"));
        assert!(extract_cwk(b"not gzip").is_err());
        let mut cut = tar_gz(&[("d/cwk", &[7u8; 2000], 0o755)]);
        cut.truncate(cut.len() / 2);
        assert!(extract_cwk(&cut).is_err());
    }
}
