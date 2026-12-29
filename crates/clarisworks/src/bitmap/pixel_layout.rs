//! Works out the pixel depth from the pixel block's length: the stored
//! bitmap has no depth field (libmwaw infers it from the size too).

/// Depths seen in the corpus or implied by colour-map sizes.
const DEPTHS: [u8; 6] = [1, 2, 4, 8, 16, 32];
/// Colour maps of direct-colour bitmaps hold at most this many entries.
const DIRECT_COLOUR_MAP_MAX: usize = 2;

/// Bytes per stored row: whole bytes, rounded up to an even count.
pub fn row_bytes(width: u32, depth: u8) -> Option<usize> {
    let bits = usize::try_from(width).ok()?.checked_mul(usize::from(depth))?;
    let bytes = bits.div_ceil(8);
    Some(bytes + bytes % 2)
}

/// The single depth whose row layout gives exactly `data_len` bytes and
/// that suits the colour map: indexed depths need 2^depth entries, direct
/// depths (16, 32) a map of at most two. `None` when no depth or several fit.
pub fn choose_depth(width: u32, height: u32, map_len: usize, data_len: usize) -> Option<u8> {
    let rows = usize::try_from(height).ok()?;
    let mut fitting = DEPTHS.into_iter().filter(|&depth| {
        let map_fits = if depth <= 8 {
            map_len == 1 << depth
        } else {
            map_len <= DIRECT_COLOUR_MAP_MAX
        };
        map_fits && row_bytes(width, depth).and_then(|row| row.checked_mul(rows)) == Some(data_len)
    });
    let depth = fitting.next()?;
    fitting.next().is_none().then_some(depth)
}

#[cfg(test)]
mod tests {
    use super::{choose_depth, row_bytes};

    #[test]
    fn rows_are_padded_to_even_bytes() {
        assert_eq!(row_bytes(125, 1), Some(16)); // corpus: 125 x 185, 2960 bytes
        assert_eq!(row_bytes(63, 4), Some(32)); // corpus: 63 x 80, 2560 bytes
        assert_eq!(row_bytes(51, 8), Some(52)); // corpus: 51 x 54, 2808 bytes
        assert_eq!(row_bytes(140, 32), Some(560));
    }

    #[test]
    fn the_colour_map_breaks_ties_between_small_depths() {
        // 3 pixels fit in 2 bytes at depth 1, 2 and 4.
        assert_eq!(choose_depth(3, 2, 16, 4), Some(4));
        assert_eq!(choose_depth(3, 2, 4, 4), Some(2));
    }

    #[test]
    fn ambiguous_or_impossible_layouts_are_rejected() {
        // 1 pixel: 2 bytes per row at depth 1 and at depth 16.
        assert_eq!(choose_depth(1, 1, 2, 2), None);
        assert_eq!(choose_depth(4, 3, 256, 13), None);
        assert_eq!(choose_depth(u32::MAX, u32::MAX, 2, 8), None);
    }
}
