//! Who made a file (`docs/format/header.md`, "Creating version and platform"):
//!
//! - bytes 0–3 hold the version of the application that saved the file: the generation
//!   byte, then a build code (`06 07 e1 00` AppleWorks 6.2.9, `05 02 99 00` ClarisWorks
//!   5.0v1 for Windows);
//! - in generations 5–6, bytes 8–11 repeat bytes 0–3 of the version that *created* the file
//!   (teacurran `docs/header.adoc`, "previous version"; corpus: 276 v5 and 60 v6 files, e.g.
//!   the 3 v6 files converted from ClarisWorks 5.0v1 for Windows hold `05 02 99 00`). In
//!   generations 1–4 these bytes are `00 01 xx xx`, no version;
//! - the header block after the document summary holds a 4-byte tag after `00 18 00 02`:
//!   `LOM!` from Mac ClarisWorks and AppleWorks, byte-reversed `!MOL` from Windows
//!   ClarisWorks, kept when AppleWorks 6 re-saves the file (teacurran `docs/keywords.adoc`;
//!   corpus: `!MOL` in 8 of 8 Windows v5 files and their 3 v6 conversions, `LOM!` in 267 Mac
//!   v5 and 57 v6 files, all before the first zone; no tag in generations 1–4).

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// The platform of the application that created the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub enum Platform {
    /// Mac ClarisWorks or AppleWorks (header tag `LOM!`).
    Mac,
    /// ClarisWorks or AppleWorks for Windows (header tag `!MOL`).
    Windows,
}

/// The versions that saved and created the file, and its platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Origin {
    /// Bytes 0–3: generation byte and build code of the application that saved the file.
    pub saved_version: [u8; 4],
    /// Bytes 8–11 of a generation 5–6 file: the version that created it, in the same form;
    /// `None` in older generations or when byte 8 is no generation byte.
    pub created_version: Option<[u8; 4]>,
    /// From the header block's tag; `None` when the file has none (generations 1–4).
    pub platform: Option<Platform>,
}

/// The tag's prefix: constant in all 335 public v5 and v6 files with a tag.
const TAG_PREFIX: [u8; 4] = [0, 0x18, 0, 2];

/// Reads the origin from the header; the platform tag is searched for before the first zone.
pub(crate) fn parse_origin(reader: &ByteReader, bytes: &[u8]) -> Origin {
    let saved_version = version_at(bytes, 0).unwrap_or_default();
    let modern = matches!(bytes.first(), Some(5..=6));
    let created_version = version_at(bytes, 8).filter(|_| modern);
    let header_end = reader.find_tags(*b"DSET").next().unwrap_or(bytes.len());
    let area = bytes.get(..header_end).unwrap_or(bytes);
    let platform = area
        .windows(8)
        .filter(|w| w[..4] == TAG_PREFIX)
        .find_map(|w| match &w[4..] {
            b"LOM!" => Some(Platform::Mac),
            b"!MOL" => Some(Platform::Windows),
            _ => None,
        });
    Origin {
        saved_version,
        created_version,
        platform: platform.filter(|_| modern),
    }
}

/// Four bytes at `at` whose first is a generation byte (1–6).
fn version_at(bytes: &[u8], at: usize) -> Option<[u8; 4]> {
    let version: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
    (1..=6).contains(&version[0]).then_some(version)
}

/// The product a generation byte stands for, as people name it (byte 2 is ClarisWorks 2,
/// 3 is ClarisWorks 3; generation 5 files are ClarisWorks 5 and AppleWorks 5 alike).
#[must_use]
pub fn product_name(generation_byte: u8) -> Option<&'static str> {
    Some(match generation_byte {
        1 => "ClarisWorks 1",
        2 => "ClarisWorks 2",
        3 => "ClarisWorks 3",
        4 => "ClarisWorks 4",
        5 => "ClarisWorks 5 or AppleWorks 5",
        6 => "AppleWorks 6",
        _ => return None,
    })
}
