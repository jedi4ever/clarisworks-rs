//! List labels of v4–6 rulers: bullet, diamond, checkbox, leader and the numbered styles
//! (Harvard outline, legal 1.2.3, A., a., 1., I., i.), and the outline level.
//!
//! Ruler bytes 10 and 11 (in the 12 bytes v4–6 put before the common part) hold the label
//! style and the level (0–10). The effective level is the stored level plus one when the
//! ruler has a label. Source: libmwaw `ClarisWksText::readParagraph`,
//! `Paragraph::updateListLevel` (style names, the Harvard and legal patterns); corpus: labels
//! in 15 public and 9 private files.

use serde::Serialize;

/// A ruler's label style (stored codes 1–11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ListStyle {
    /// A diamond (code 1).
    Diamond,
    /// A bullet (code 2).
    Bullet,
    /// A checkbox (code 3).
    Checkbox,
    /// I., A., 1., a., then (1), (a), i) by level.
    Harvard,
    /// A `+` leader (code 5).
    Leader,
    /// 1., 1.1., 1.1.1.: every level's number.
    Legal,
    /// A., B., C. (code 7).
    UpperAlpha,
    /// a., b., c. (code 8).
    LowerAlpha,
    /// 1., 2., 3. (code 9).
    Numeric,
    /// I., II., III. (code 10).
    UpperRoman,
    /// i., ii., iii. (code 11).
    LowerRoman,
}

/// The list a paragraph belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ListLabel {
    /// The label style.
    pub style: ListStyle,
    /// Outline level from 1.
    pub level: u8,
}

/// Reads the label of a 108-byte (v4–6) ruler record; `None` without a label.
#[must_use]
pub fn read_list_label(record: &[u8]) -> Option<ListLabel> {
    if record.len() != 108 {
        return None;
    }
    let stored_level = *record.get(11)?;
    let style = match record.get(10)? {
        1 => ListStyle::Diamond,
        2 => ListStyle::Bullet,
        3 => ListStyle::Checkbox,
        4 => ListStyle::Harvard,
        5 => ListStyle::Leader,
        6 => ListStyle::Legal,
        7 => ListStyle::UpperAlpha,
        8 => ListStyle::LowerAlpha,
        9 => ListStyle::Numeric,
        10 => ListStyle::UpperRoman,
        11 => ListStyle::LowerRoman,
        _ => return None,
    };
    let level = if stored_level <= 10 { stored_level + 1 } else { 1 };
    Some(ListLabel { style, level })
}

impl ListLabel {
    /// The label text, given the item numbers of levels 1 up to this one (the last is this
    /// item's number, from 1).
    #[must_use]
    pub fn text(&self, numbers: &[u32]) -> String {
        let n = numbers.last().copied().unwrap_or(1).max(1);
        match self.style {
            ListStyle::Diamond => "\u{25ca}".into(),
            ListStyle::Bullet => "\u{2022}".into(),
            ListStyle::Checkbox => "\u{25a1}".into(),
            ListStyle::Leader => "+".into(),
            ListStyle::Numeric => format!("{n}."),
            ListStyle::UpperAlpha => format!("{}.", alpha(n).to_uppercase()),
            ListStyle::LowerAlpha => format!("{}.", alpha(n)),
            ListStyle::UpperRoman => format!("{}.", roman(n).to_uppercase()),
            ListStyle::LowerRoman => format!("{}.", roman(n)),
            ListStyle::Legal => {
                let parts: Vec<String> = numbers.iter().map(|n| n.max(&1).to_string()).collect();
                format!("{}.", parts.join("."))
            }
            ListStyle::Harvard => harvard(self.level, n),
        }
    }
}

fn harvard(level: u8, n: u32) -> String {
    match level {
        1 => format!("{}.", roman(n).to_uppercase()),
        2 => format!("{}.", alpha(n).to_uppercase()),
        3 => format!("{n}."),
        4 => format!("{}.", alpha(n)),
        l if l % 3 == 2 => format!("({n})"),
        l if l % 3 == 0 => format!("({})", alpha(n)),
        _ => format!("{})", roman(n)),
    }
}

/// a, b, … z, aa, ab, …
fn alpha(mut n: u32) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(b'a' + u8::try_from(n % 26).unwrap_or(0));
        n /= 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// Roman numeral values and digits, largest first.
const PARTS: [(u32, &str); 13] = [
    (1000, "m"),
    (900, "cm"),
    (500, "d"),
    (400, "cd"),
    (100, "c"),
    (90, "xc"),
    (50, "l"),
    (40, "xl"),
    (10, "x"),
    (9, "ix"),
    (5, "v"),
    (4, "iv"),
    (1, "i"),
];

/// Lower-case Roman numerals (plain digits past 3999).
fn roman(n: u32) -> String {
    if n >= 4000 {
        return n.to_string();
    }
    let (mut n, mut out) = (n, String::new());
    for (value, digits) in PARTS {
        while n >= value {
            out.push_str(digits);
            n -= value;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{read_list_label, ListLabel, ListStyle};

    fn record(style: u8, level: u8) -> Vec<u8> {
        let mut out = vec![0u8; 108];
        out[10] = style;
        out[11] = level;
        out
    }

    #[test]
    fn reads_style_and_level() {
        assert_eq!(
            read_list_label(&record(9, 0)),
            Some(ListLabel {
                style: ListStyle::Numeric,
                level: 1
            })
        );
        assert_eq!(read_list_label(&record(4, 2)).unwrap().level, 3);
        assert_eq!(read_list_label(&record(0, 3)), None);
        assert_eq!(read_list_label(&record(0xff, 0xff)), None);
        assert_eq!(read_list_label(&[0u8; 96]), None);
    }

    #[test]
    fn writes_labels() {
        let label = |style, level| ListLabel { style, level };
        assert_eq!(label(ListStyle::Bullet, 1).text(&[3]), "\u{2022}");
        assert_eq!(label(ListStyle::Numeric, 1).text(&[12]), "12.");
        assert_eq!(label(ListStyle::UpperAlpha, 1).text(&[28]), "AB.");
        assert_eq!(label(ListStyle::LowerRoman, 1).text(&[14]), "xiv.");
        assert_eq!(label(ListStyle::Legal, 3).text(&[2, 1, 4]), "2.1.4.");
        assert_eq!(label(ListStyle::Harvard, 1).text(&[4]), "IV.");
        assert_eq!(label(ListStyle::Harvard, 2).text(&[2]), "B.");
        assert_eq!(label(ListStyle::Harvard, 5).text(&[1, 1, 1, 1, 7]), "(7)");
    }
}
