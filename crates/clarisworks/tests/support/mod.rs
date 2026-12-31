//! Builds small synthetic ClarisWorks files for tests.
//!
//! The layout follows the text-frame description in `docs/format/text-frames.md`.
// Fixtures are tiny, so length casts to u16/u32 cannot truncate.
#![allow(dead_code, clippy::cast_possible_truncation)]

pub mod bitmap;
pub mod cell_format;
pub mod gradients;
pub mod graphics;
pub mod layout;
pub mod library;
pub mod marks;
pub mod pict;
pub mod presentation;
pub mod quicktime;
pub mod rulers;
pub mod sheet_geometry;
pub mod stored_columns;
pub mod styles;
pub mod summary;
pub mod table;
pub mod table_db;
pub mod table_styles;
pub mod tokens;

/// Offset of the document-kind byte for each generation byte.
pub fn kind_offset(generation: u8) -> usize {
    match generation {
        1 => 242,
        2 | 3 => 248,
        4 => 256,
        5 => 268,
        _ => 278,
    }
}

/// A file header followed by zero padding up to `len` bytes.
pub fn header(generation: u8, kind: u8, len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len.max(kind_offset(generation) + 1)];
    out[0] = generation;
    out[1] = 0x07;
    out[2] = 0xe1;
    out[4..8].copy_from_slice(b"BOBO");
    out[kind_offset(generation)] = kind;
    out
}

/// One character run: start, font id, face bits, size.
pub struct Run {
    pub start: u32,
    pub font: u16,
    pub face: u16,
    pub size: u8,
}

pub struct TextFrameSpec<'a> {
    pub generation: u8,
    pub zone_id: u16,
    pub text_type: u8,
    pub chunks: Vec<&'a [u8]>,
    pub runs: Vec<Run>,
    /// Token block plus field names (`tokens::token_blocks`); empty = no tokens.
    pub tokens: Vec<u8>,
    /// Colour index per run (missing entries are 1, black).
    pub colors: Vec<u8>,
    /// Paragraph runs: start and style/ruler reference.
    pub paragraphs: Vec<(u32, i16)>,
}

impl<'a> TextFrameSpec<'a> {
    pub fn main(generation: u8, chunks: Vec<&'a [u8]>) -> Self {
        TextFrameSpec {
            generation,
            zone_id: 1,
            text_type: 0,
            chunks,
            runs: vec![],
            tokens: vec![],
            colors: vec![],
            paragraphs: vec![],
        }
    }
}

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// Serialises a text DSET zone plus its trailing blocks.
pub fn text_frame(spec: &TextFrameSpec) -> Vec<u8> {
    let joined: usize = spec.chunks.iter().map(|c| c.len()).sum();
    let num_chars = joined.saturating_sub(1) as u32; // the final NUL is not counted
    let mut body = Vec::new();
    be16(&mut body, 0); // numData: no children in this fixture
    be32(&mut body, 0); // selection start
    be32(&mut body, 0); // selection end
    body.push(spec.text_type);
    body.push(0);
    body.push(1); // zone kind: text
    body.push(0);
    be16(&mut body, spec.zone_id);
    be16(&mut body, 0); // unknown
    be16(&mut body, 0); // father id
    be32(&mut body, num_chars);
    be16(&mut body, spec.chunks.len() as u16);
    be16(&mut body, spec.paragraphs.len() as u16);
    be16(&mut body, spec.runs.len() as u16);
    let mut out = b"DSET".to_vec();
    be32(&mut out, body.len() as u32);
    out.extend_from_slice(&body);
    out.extend_from_slice(&paragraph_block(spec));
    out.extend_from_slice(&font_block(spec));
    if spec.tokens.is_empty() {
        be32(&mut out, 0); // block 2: tokens (empty)
    } else {
        out.extend_from_slice(&spec.tokens);
    }
    be32(&mut out, (spec.chunks.len() * 10) as u32);
    let mut logical = 0u32;
    for chunk in &spec.chunks {
        be32(&mut out, logical);
        be16(&mut out, chunk.len() as u16);
        out.extend_from_slice(&[0, 0, 0, 0]);
        logical += chunk.len() as u32;
    }
    for chunk in &spec.chunks {
        be32(&mut out, chunk.len() as u32);
        out.extend_from_slice(chunk);
    }
    out
}

fn font_block(spec: &TextFrameSpec) -> Vec<u8> {
    let entry = match spec.generation {
        1..=3 => 10,
        4 | 5 => 12,
        _ => 18,
    };
    let mut out = Vec::new();
    be32(&mut out, (spec.runs.len() * entry) as u32);
    for (index, run) in spec.runs.iter().enumerate() {
        let start = out.len();
        be32(&mut out, run.start);
        be16(&mut out, run.font);
        be16(&mut out, run.face);
        out.push(run.size);
        out.push(spec.colors.get(index).copied().unwrap_or(1));
        out.resize(start + entry, 0);
    }
    out
}

fn paragraph_block(spec: &TextFrameSpec) -> Vec<u8> {
    let entry = if spec.generation == 1 { 6 } else { 8 };
    let mut out = Vec::new();
    be32(&mut out, (spec.paragraphs.len() * entry) as u32);
    for (start, reference) in &spec.paragraphs {
        be32(&mut out, *start);
        out.extend_from_slice(&reference.to_be_bytes());
        if entry == 8 {
            be16(&mut out, 0);
        }
    }
    out
}

/// A complete word-processing document holding the given frames.
pub fn document(generation: u8, frames: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header(generation, 1, 512);
    for frame in frames {
        out.extend_from_slice(frame);
    }
    out
}
