//! Which rows and columns of a table go on which page.
//!
//! Rows fill a page down to the available height (at least one per page); columns form
//! bands that fit the available width (at least one per band). A spreadsheet printed with
//! its saved settings goes across first, as AppleWorks prints: the first rows of every column
//! band, then the next rows (emulator prints of the public stationery: page 2 always shows
//! the next columns of the same rows). Other tables go down first.

use std::ops::Range;

/// The body rows of each page: as many as fit `room` (at least one per page), a new page
/// before each row in `breaks` (saved page breaks); one empty page when there are none.
#[must_use]
pub fn row_pages(rows: &[usize], heights: &[f32], room: f32, breaks: &[usize]) -> Vec<Vec<usize>> {
    let mut pages = vec![Vec::new()];
    let mut used = 0.0;
    for &row in rows {
        let last = pages.last_mut().expect("never empty");
        let full = used + heights[row] > room + 0.01 || breaks.contains(&row);
        if !last.is_empty() && full {
            pages.push(vec![row]);
            used = heights[row];
        } else {
            last.push(row);
            used += heights[row];
        }
    }
    pages
}

/// Consecutive column ranges that each fit `width` (a band holds at least one column).
#[must_use]
pub fn column_bands(widths: &[f32], width: f32) -> Vec<Range<usize>> {
    let mut bands = Vec::new();
    let (mut start, mut used) = (0, 0.0);
    for (index, w) in widths.iter().enumerate() {
        if index > start && used + w > width + 0.01 {
            bands.push(start..index);
            (start, used) = (index, 0.0);
        }
        used += w;
    }
    if start < widths.len() {
        bands.push(start..widths.len());
    }
    bands
}

/// Every (column band, row chunk) pair in printing order: across first (all bands of the
/// first rows, then the next rows) or down first.
#[must_use]
pub fn page_order<'a>(
    bands: &'a [Range<usize>],
    chunks: &'a [Vec<usize>],
    across_first: bool,
) -> Vec<(&'a Range<usize>, &'a [usize])> {
    if across_first {
        chunks
            .iter()
            .flat_map(|chunk| bands.iter().map(move |band| (band, chunk.as_slice())))
            .collect()
    } else {
        bands
            .iter()
            .flat_map(|band| chunks.iter().map(move |chunk| (band, chunk.as_slice())))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_fill_the_room_and_bands_fit_the_width() {
        assert_eq!(
            row_pages(&[0, 1, 2], &[10.0, 10.0, 10.0], 20.0, &[]),
            vec![vec![0, 1], vec![2]]
        );
        assert_eq!(
            row_pages(&[0, 1, 2], &[10.0, 10.0, 10.0], 50.0, &[1]),
            vec![vec![0], vec![1, 2]]
        );
        assert_eq!(row_pages(&[], &[], 20.0, &[]), vec![Vec::<usize>::new()]);
        assert_eq!(column_bands(&[50.0, 50.0, 50.0], 100.0), vec![0..2, 2..3]);
    }

    #[test]
    fn across_first_prints_every_band_of_the_first_rows_first() {
        let bands = [0..2, 2..3];
        let chunks = [vec![0, 1], vec![2]];
        let order = |across| -> Vec<(usize, usize)> {
            page_order(&bands, &chunks, across)
                .into_iter()
                .map(|(band, rows)| (band.start, rows[0]))
                .collect()
        };
        assert_eq!(order(true), vec![(0, 0), (2, 0), (0, 2), (2, 2)]);
        assert_eq!(order(false), vec![(0, 0), (0, 2), (2, 0), (2, 2)]);
    }
}
