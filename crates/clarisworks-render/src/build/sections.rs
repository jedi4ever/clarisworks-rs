//! The text sections of a frame (`TextFrame.sections`) as [`SectionStart`]s: a section
//! starts at the paragraph after its section break (0x0c), with the stored column widths
//! and gaps (`docs/format/graphics.md`, "Text sections").

use crate::style::SectionStart;
use clarisworks::TextSection;

/// The section of `sections` (a frame's) starting at byte `offset`, if one does.
#[must_use]
pub fn section_start(sections: &[TextSection], offset: usize) -> Option<SectionStart> {
    let section = sections
        .iter()
        .find(|section| section.position as usize == offset)?;
    let mut left = 0.0;
    let mut columns = Vec::new();
    for (width, gap) in section.column_layout().unwrap_or_default() {
        left += f32::from(gap);
        columns.push((left, f32::from(width)));
        left += f32::from(width);
    }
    Some(SectionStart {
        columns,
        new_page: section.starts_new_page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_follow_each_other_with_their_gaps() {
        let mut column_widths = [0; clarisworks::MAX_SECTION_COLUMNS];
        let mut column_gaps = [0; clarisworks::MAX_SECTION_COLUMNS];
        column_widths[..2].copy_from_slice(&[228, 228]);
        column_gaps[1] = 12;
        let sections = [TextSection {
            position: 5,
            columns: 2,
            column_widths,
            column_gaps,
            ..TextSection::default()
        }];
        let start = section_start(&sections, 5).unwrap();
        assert_eq!(start.columns, [(0.0, 228.0), (240.0, 228.0)]);
        assert!(!start.new_page);
        assert_eq!(section_start(&sections, 4), None);
    }
}
