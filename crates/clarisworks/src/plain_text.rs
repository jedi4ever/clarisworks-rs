//! Renders a frame's raw text as plain text, following libmwaw's
//! `ClarisWksText::sendText`: CR is a paragraph end (the final one is
//! dropped), a page break (0x0b) becomes a line break, tabs and soft line
//! breaks stay, other control bytes (field and anchor markers) are removed.

use crate::Encoding;

pub fn render(text: &[u8], encoding: Encoding) -> String {
    let body = text.strip_suffix(b"\r").unwrap_or(text);
    encoding
        .decode(body)
        .chars()
        .filter_map(|c| match c {
            '\r' | '\u{b}' => Some('\n'),
            '\t' | '\n' => Some(c),
            c if (c as u32) < 0x20 => None,
            c => Some(c),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::Encoding;

    #[test]
    fn drops_control_markers_but_keeps_layout_characters() {
        assert_eq!(render(b"a\x06b\tc\re\r", Encoding::MacRoman), "ab\tc\ne");
    }

    #[test]
    fn turns_page_breaks_into_line_breaks() {
        assert_eq!(render(b"one.\x0btwo", Encoding::MacRoman), "one.\ntwo");
    }
}
