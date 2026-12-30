//! SHA-256 verification against a release's `SHA256SUMS` (`sha256sum` output, whose names
//! may carry `./` or a binary-mode `*`). A missing entry or a mismatch fails closed.

use sha2::{Digest, Sha256};

/// Lowercase hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            use std::fmt::Write;
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The expected digest of `name` in a `SHA256SUMS` file.
pub fn expected(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim_end().split_once(char::is_whitespace)?;
        let file = file.trim_start();
        let file = file.strip_prefix('*').unwrap_or(file);
        let file = file.strip_prefix("./").unwrap_or(file);
        let valid = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
        (valid && file == name).then(|| hash.to_ascii_lowercase())
    })
}

/// Checks `bytes` (the file `name`) against `sums`; `Ok` is the verified digest.
pub fn verify(bytes: &[u8], name: &str, sums: &str) -> Result<String, String> {
    let want = expected(sums, name).ok_or_else(|| format!("{name} is not listed in SHA256SUMS"))?;
    let got = sha256_hex(bytes);
    if got == want {
        Ok(got)
    } else {
        Err(format!(
            "checksum mismatch for {name}: expected {want}, got {got}; nothing was changed"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn hashes_like_sha256sum() {
        assert_eq!(sha256_hex(b"abc"), ABC);
    }

    #[test]
    fn reads_every_sha256sum_name_form() {
        for line in [
            format!("{ABC}  ./a.tar.gz"),
            format!("{ABC}  a.tar.gz"),
            format!("{ABC} *a.tar.gz"),
            format!("{}  ./a.tar.gz\r", ABC.to_uppercase()),
        ] {
            let sums = format!("{}  ./other\n{line}\n", "0".repeat(64));
            assert_eq!(expected(&sums, "a.tar.gz").as_deref(), Some(ABC), "{line}");
        }
        assert_eq!(expected(&format!("{ABC}  ./a.tar.gz.sig"), "a.tar.gz"), None);
        assert_eq!(expected("abc  a.tar.gz", "a.tar.gz"), None);
    }

    #[test]
    fn fails_closed() {
        let sums = format!("{ABC}  ./a.tar.gz\n");
        assert_eq!(verify(b"abc", "a.tar.gz", &sums).unwrap(), ABC);
        let mismatch = verify(b"abd", "a.tar.gz", &sums).unwrap_err();
        assert!(mismatch.contains("checksum mismatch"), "{mismatch}");
        let missing = verify(b"abc", "b.tar.gz", &sums).unwrap_err();
        assert!(missing.contains("not listed"), "{missing}");
    }
}
