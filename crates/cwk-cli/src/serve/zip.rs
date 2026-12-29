//! A minimal ZIP writer for the Markdown download (ADR 0028): files stored uncompressed
//! (method 0) with their CRC-32, UTF-8 names, no ZIP64. Pictures are PNG or JPEG already,
//! so deflate would gain little; writing the format ourselves keeps the tree free of a
//! compression dependency.

/// ZIP's CRC-32 (IEEE 802.3, reflected, polynomial 0xEDB88320).
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Version needed to extract: 2.0 (stored files, folders).
const VERSION: u16 = 20;
/// General-purpose flag bit 11: the name is UTF-8.
const UTF8_NAMES: u16 = 1 << 11;
/// MS-DOS date of 1980-01-01, the earliest a ZIP can say.
const DOS_DATE: u16 = (1 << 5) | 1;

fn put16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// The fields local and central headers share, from "version needed" to the name length.
fn common(out: &mut Vec<u8>, crc: u32, size: u32, name: &str) -> Option<()> {
    put16(out, VERSION);
    put16(out, UTF8_NAMES);
    put16(out, 0); // stored
    put16(out, 0); // time 00:00
    put16(out, DOS_DATE);
    put32(out, crc);
    put32(out, size);
    put32(out, size);
    put16(out, u16::try_from(name.len()).ok()?);
    put16(out, 0); // no extra field
    Some(())
}

/// `files` (name, bytes) as one ZIP archive; `None` past the classic format's limits
/// (65535 files, 4 GiB) or for a name that is absolute or climbs out (`..`).
#[must_use]
pub fn zip_stored(files: &[(String, &[u8])]) -> Option<Vec<u8>> {
    let count = u16::try_from(files.len()).ok()?;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, bytes) in files {
        let unsafe_name = name.is_empty()
            || name.starts_with('/')
            || name.contains('\\')
            || name.split('/').any(|part| part == ".." || part.is_empty());
        if unsafe_name {
            return None;
        }
        let (crc, size, offset) = (
            crc32(bytes),
            u32::try_from(bytes.len()).ok()?,
            u32::try_from(out.len()).ok()?,
        );
        put32(&mut out, 0x0403_4b50);
        common(&mut out, crc, size, name)?;
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(bytes);
        put32(&mut central, 0x0201_4b50);
        put16(&mut central, VERSION); // made by: MS-DOS attributes, version 2.0
        common(&mut central, crc, size, name)?;
        put16(&mut central, 0); // comment length
        put16(&mut central, 0); // disk number
        put16(&mut central, 0); // internal attributes
        put32(&mut central, 0); // external attributes
        put32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let (central_at, central_size) = (u32::try_from(out.len()).ok()?, u32::try_from(central.len()).ok()?);
    out.extend_from_slice(&central);
    put32(&mut out, 0x0605_4b50);
    put32(&mut out, 0); // this disk, disk with the directory
    put16(&mut out, count);
    put16(&mut out, count);
    put32(&mut out, central_size);
    put32(&mut out, central_at);
    put16(&mut out, 0); // comment length
    Some(out)
}

#[cfg(test)]
#[path = "zip_test.rs"]
mod tests;
