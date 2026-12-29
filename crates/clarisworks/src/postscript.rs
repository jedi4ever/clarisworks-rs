//! Embedded Encapsulated PostScript: a 32-bit length followed by the EPS
//! program text, stored where a placed picture would be.
//! Layout: `docs/format/postscript.md`.

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// One embedded EPS program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostScript {
    /// File offset of the PostScript text (after its length word).
    pub offset: usize,
    /// The program as stored: `%!PS-Adobe-… EPSF-…` up to the stored length.
    #[serde(skip)]
    pub data: Vec<u8>,
}

/// Every EPS program starts with this comment (Adobe DSC 3.0, EPSF 3.0).
const SIGNATURE: &[u8] = b"%!PS-Adobe-";
/// The first line must also name the EPSF version.
const EPSF_MARK: &[u8] = b" EPSF-";
const BOUNDING_BOX: &[u8] = b"%%BoundingBox:";

/// Every length-prefixed EPS program in the file, in file order.
pub fn find_postscript(reader: &ByteReader, bytes: &[u8]) -> Vec<PostScript> {
    let mut found = Vec::new();
    let mut search_from = 0;
    while let Some(hit) = find(bytes, SIGNATURE, search_from) {
        search_from = hit + 1;
        if let Some(program) = parse_postscript(reader, hit) {
            search_from = hit + program.data.len();
            found.push(program);
        }
    }
    found
}

/// Tries the program whose text starts at `start`; its length word sits just before.
fn parse_postscript(reader: &ByteReader, start: usize) -> Option<PostScript> {
    let len = reader.u32_at(start.checked_sub(4)?)? as usize;
    let data = reader.slice(start, len)?;
    let first_line = data.split(|&b| b == b'\r' || b == b'\n').next()?;
    find(first_line, EPSF_MARK, 0)?;
    Some(PostScript {
        offset: start,
        data: data.to_vec(),
    })
}

impl PostScript {
    /// The `%%BoundingBox:` comment as lower-left x, y, upper-right x, y
    /// (points), if present in the header and made of four integers.
    #[must_use]
    pub fn bounding_box(&self) -> Option<[i32; 4]> {
        let line = self
            .data
            .split(|&b| b == b'\r' || b == b'\n')
            .take_while(|line| line.starts_with(b"%"))
            .find_map(|line| line.strip_prefix(BOUNDING_BOX))?;
        let text = std::str::from_utf8(line).ok()?;
        let mut numbers = text.split_whitespace().map(|n| n.parse::<i32>().ok());
        let bbox = [
            numbers.next()??,
            numbers.next()??,
            numbers.next()??,
            numbers.next()??,
        ];
        numbers.next().is_none().then_some(bbox)
    }
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}
