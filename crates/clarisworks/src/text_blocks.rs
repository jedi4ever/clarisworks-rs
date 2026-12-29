//! The length-prefixed blocks that follow a text DSET zone:
//! paragraph runs, character runs, tokens, chunk descriptors, then the
//! text chunks themselves (libmwaw `ClarisWksText::readDSETZone`).

use crate::byte_reader::ByteReader;

/// A block body; its 32-bit big-endian length sits just before it.
#[derive(Debug, Clone, Copy)]
pub struct Block<'a> {
    pub body: &'a [u8],
    /// Offset of the byte after this block.
    pub next: usize,
}

/// Reads the block whose length word starts at `offset`.
pub fn read_block<'a>(reader: &ByteReader<'a>, offset: usize) -> Option<Block<'a>> {
    let len = reader.u32_at(offset)? as usize;
    let start = offset.checked_add(4)?;
    let body = reader.slice(start, len)?;
    Some(Block {
        body,
        next: start + len,
    })
}

/// Reads `count` consecutive blocks starting at `offset`.
pub fn read_blocks<'a>(reader: &ByteReader<'a>, offset: usize, count: usize) -> Option<Vec<Block<'a>>> {
    let mut blocks = Vec::with_capacity(count.min(64));
    let mut next = offset;
    for _ in 0..count {
        let block = read_block(reader, next)?;
        next = block.next;
        blocks.push(block);
    }
    Some(blocks)
}

/// One ten-byte chunk descriptor: logical text offset and payload length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkDescriptor {
    pub logical_offset: u32,
    pub length: u16,
}

const DESCRIPTOR_SIZE: usize = 10;

/// Decodes the descriptor block. It must hold exactly `count` entries
/// whose logical offsets advance by the previous payload length.
pub fn parse_descriptors(body: &[u8], count: usize) -> Option<Vec<ChunkDescriptor>> {
    if body.len() != count.checked_mul(DESCRIPTOR_SIZE)? {
        return None;
    }
    let reader = ByteReader::new(body);
    let mut expected = 0u32;
    let mut descriptors = Vec::with_capacity(count);
    for offset in (0..body.len()).step_by(DESCRIPTOR_SIZE) {
        let descriptor = ChunkDescriptor {
            logical_offset: reader.u32_at(offset)?,
            length: reader.u16_at(offset + 4)?,
        };
        if descriptor.logical_offset != expected {
            return None;
        }
        expected = expected.checked_add(u32::from(descriptor.length))?;
        descriptors.push(descriptor);
    }
    Some(descriptors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_consecutive_blocks_including_empty_ones() {
        let bytes = [0, 0, 0, 0, 0, 0, 0, 2, b'h', b'i'];
        let blocks = read_blocks(&ByteReader::new(&bytes), 0, 2).unwrap();
        assert_eq!(blocks[0].body, b"");
        assert_eq!(blocks[1].body, b"hi");
        assert_eq!(blocks[1].next, bytes.len());
    }

    #[test]
    fn rejects_a_block_longer_than_the_file() {
        let bytes = [0, 0, 0, 9, 1, 2];
        assert!(read_block(&ByteReader::new(&bytes), 0).is_none());
    }

    #[test]
    fn rejects_descriptors_whose_offsets_do_not_advance() {
        let mut body = vec![0, 0, 0, 0, 0, 3, 0, 0, 0, 0];
        body.extend_from_slice(&[0, 0, 0, 2, 0, 1, 0, 0, 0, 0]);
        assert!(parse_descriptors(&body, 2).is_none());
        body[13] = 3;
        assert_eq!(parse_descriptors(&body, 2).unwrap()[1].logical_offset, 3);
    }
}
