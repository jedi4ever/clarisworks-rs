//! Builders for the token block of a text frame and for graphics-group
//! zones that link to other zones (`docs/format/text-tokens.md`).

/// One token entry: character position, type and the two type-specific words.
pub struct TokenSpec {
    pub position: u32,
    /// 0 footnote, 1 graphic, 2 page number, 3 field.
    pub kind: u16,
    /// Page-number variant (type 2); unknown for the other types.
    pub variant: u16,
    pub zone_id: u16,
    /// Name written after the block, for field tokens (type 3).
    pub field_name: Option<&'static [u8]>,
}

impl TokenSpec {
    pub fn new(position: u32, kind: u16, zone_id: u16) -> Self {
        TokenSpec {
            position,
            kind,
            variant: 0,
            zone_id,
            field_name: None,
        }
    }

    pub fn field(position: u32, name: &'static [u8]) -> Self {
        TokenSpec {
            field_name: Some(name),
            ..TokenSpec::new(position, 3, 0)
        }
    }
}

/// Entry size: 32 bytes up to ClarisWorks 5, 36 in AppleWorks 6.
pub fn entry_size(generation: u8) -> usize {
    if generation >= 6 {
        36
    } else {
        32
    }
}

/// The token block (length word included) followed by the field-name blocks.
pub fn token_blocks(generation: u8, tokens: &[TokenSpec]) -> Vec<u8> {
    let size = entry_size(generation);
    let mut out = ((tokens.len() * size) as u32).to_be_bytes().to_vec();
    for token in tokens {
        let start = out.len();
        out.extend_from_slice(&token.position.to_be_bytes());
        out.extend_from_slice(&token.kind.to_be_bytes());
        out.extend_from_slice(&token.variant.to_be_bytes());
        out.extend_from_slice(&token.zone_id.to_be_bytes());
        out.resize(start + size, 0);
    }
    for name in tokens.iter().filter_map(|t| t.field_name) {
        out.extend_from_slice(&(name.len() as u32 + 1).to_be_bytes());
        out.push(name.len() as u8);
        out.extend_from_slice(name);
    }
    out
}

/// Object type bytes (v2 and later).
pub const ZONE_OBJECT: u8 = 1;
pub const RECTANGLE: u8 = 3;
pub const PICTURE: u8 = 8;

/// A graphics-group DSET zone (kind 0) holding `objects`: (type byte,
/// referenced zone id for zone objects).
pub fn group_zone(generation: u8, zone_id: u16, objects: &[(u8, u16)]) -> Vec<u8> {
    const HEADER_SIZE: usize = 72;
    let record_size: usize = if generation >= 6 { 52 } else { 46 };
    let id_at = if generation == 1 { 30 } else { 32 };
    let size = 12 + HEADER_SIZE + record_size * objects.len();
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&(size as u32).to_be_bytes());
    out.extend_from_slice(&(objects.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0xff, 0xff, 0, 0]);
    out.extend_from_slice(&(record_size as u16).to_be_bytes());
    out.extend_from_slice(&(HEADER_SIZE as u16).to_be_bytes());
    out.extend_from_slice(&[0, 1, 0, 0]); // text type, ?, zone kind 0 = graphics, 0
    out.extend_from_slice(&zone_id.to_be_bytes());
    out.resize(8 + size - record_size * objects.len(), 0);
    for &(kind, child) in objects {
        let start = out.len();
        out.push(kind);
        out.resize(start + id_at, 0);
        out.extend_from_slice(&child.to_be_bytes());
        out.resize(start + record_size, 0);
    }
    out
}
