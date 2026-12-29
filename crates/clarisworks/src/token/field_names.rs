//! Field names of mail-merge tokens: one block per field token, in token
//! order, right after the token block. Each block body is a Pascal
//! string (length byte = block length − 1).

use crate::byte_reader::ByteReader;
use crate::text_blocks::read_block;

/// Reads `count` name blocks starting at `offset`; returns the names and
/// the offset after the last one. `None` if any block does not validate.
pub fn read(reader: &ByteReader, offset: usize, count: usize) -> Option<(Vec<Vec<u8>>, usize)> {
    let mut names = Vec::with_capacity(count.min(64));
    let mut next = offset;
    for _ in 0..count {
        let block = read_block(reader, next)?;
        let (&len, name) = block.body.split_first()?;
        if usize::from(len) != name.len() {
            return None;
        }
        names.push(name.to_vec());
        next = block.next;
    }
    Some((names, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pascal_strings_in_blocks() {
        let bytes = [0, 0, 0, 3, 2, b'h', b'i', 0, 0, 0, 1, 0];
        let (names, next) = read(&ByteReader::new(&bytes), 0, 2).unwrap();
        assert_eq!(names, [b"hi".to_vec(), Vec::new()]);
        assert_eq!(next, bytes.len());
    }

    #[test]
    fn rejects_a_length_byte_that_disagrees_with_the_block() {
        let bytes = [0, 0, 0, 3, 5, b'h', b'i'];
        assert!(read(&ByteReader::new(&bytes), 0, 1).is_none());
    }
}
