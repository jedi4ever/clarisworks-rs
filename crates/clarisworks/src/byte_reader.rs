//! Bounds-checked big-endian reads. Every read returns `None` past the end,
//! so malformed files can never cause a panic.

/// A read-only view of the file with big-endian accessors.
#[derive(Clone, Copy)]
pub struct ByteReader<'a> {
    bytes: &'a [u8],
}

impl<'a> ByteReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        ByteReader { bytes }
    }

    pub fn u8_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(offset).copied()
    }

    pub fn u16_at(&self, offset: usize) -> Option<u16> {
        let b = self.slice(offset, 2)?;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }

    pub fn u32_at(&self, offset: usize) -> Option<u32> {
        let b = self.slice(offset, 4)?;
        Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn i8_at(&self, offset: usize) -> Option<i8> {
        self.u8_at(offset).map(|b| i8::from_be_bytes([b]))
    }

    pub fn i16_at(&self, offset: usize) -> Option<i16> {
        self.u16_at(offset).map(|v| i16::from_be_bytes(v.to_be_bytes()))
    }

    pub fn i32_at(&self, offset: usize) -> Option<i32> {
        self.u32_at(offset).map(|v| i32::from_be_bytes(v.to_be_bytes()))
    }

    /// `len` bytes starting at `offset`, if they are all inside the file.
    pub fn slice(&self, offset: usize, len: usize) -> Option<&'a [u8]> {
        let end = offset.checked_add(len)?;
        self.bytes.get(offset..end)
    }

    /// Offsets of every occurrence of a four-byte tag, in file order.
    pub fn find_tags(&self, tag: [u8; 4]) -> impl Iterator<Item = usize> + 'a {
        let bytes = self.bytes;
        bytes
            .windows(4)
            .enumerate()
            .filter(move |(_, w)| *w == tag)
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::ByteReader;

    #[test]
    fn reads_big_endian_and_stops_at_the_end() {
        let reader = ByteReader::new(&[0x12, 0x34, 0x56, 0x78]);
        assert_eq!(reader.u16_at(0), Some(0x1234));
        assert_eq!(reader.u32_at(0), Some(0x1234_5678));
        assert_eq!(reader.u16_at(3), None);
        assert_eq!(reader.slice(usize::MAX, 2), None);
    }

    #[test]
    fn finds_overlapping_tags() {
        let reader = ByteReader::new(b"xxDSETyyDSET");
        assert_eq!(reader.find_tags(*b"DSET").collect::<Vec<_>>(), vec![2, 8]);
    }
}
