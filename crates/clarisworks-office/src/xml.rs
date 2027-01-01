//! A small XML writer for the package parts: elements, attributes and escaped text, with no
//! indentation (the parts are read by programs; golden tests compare them after formatting).

use std::fmt::Write;

/// Builds one XML part as a string.
#[derive(Debug, Default)]
pub struct Xml {
    out: String,
    open: Vec<&'static str>,
}

impl Xml {
    /// A part starting with the XML declaration.
    #[must_use]
    pub fn document() -> Self {
        Xml {
            out: "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n".to_string(),
            open: Vec::new(),
        }
    }

    /// A fragment without declaration (parts of a part).
    #[must_use]
    pub fn fragment() -> Self {
        Xml::default()
    }

    /// Opens `<name attrs…>`.
    pub fn open(&mut self, name: &'static str, attrs: &[(&str, &str)]) -> &mut Self {
        self.tag(name, attrs);
        self.out.push('>');
        self.open.push(name);
        self
    }

    /// Writes `<name attrs…/>`.
    pub fn empty(&mut self, name: &str, attrs: &[(&str, &str)]) -> &mut Self {
        self.tag(name, attrs);
        self.out.push_str("/>");
        self
    }

    /// Writes `<name attrs…>text</name>`.
    pub fn text_element(&mut self, name: &str, attrs: &[(&str, &str)], text: &str) -> &mut Self {
        self.tag(name, attrs);
        self.out.push('>');
        escape_into(&mut self.out, text, false);
        let _ = write!(self.out, "</{name}>");
        self
    }

    /// Already well-formed XML (a fragment built elsewhere).
    pub fn raw(&mut self, xml: &str) -> &mut Self {
        self.out.push_str(xml);
        self
    }

    /// Closes the innermost open element.
    pub fn close(&mut self) -> &mut Self {
        if let Some(name) = self.open.pop() {
            let _ = write!(self.out, "</{name}>");
        }
        self
    }

    /// The finished XML; closes what is still open.
    #[must_use]
    pub fn finish(mut self) -> String {
        while !self.open.is_empty() {
            self.close();
        }
        self.out
    }

    fn tag(&mut self, name: &str, attrs: &[(&str, &str)]) {
        let _ = write!(self.out, "<{name}");
        for (key, value) in attrs {
            let _ = write!(self.out, " {key}=\"");
            escape_into(&mut self.out, value, true);
            self.out.push('"');
        }
    }
}

/// Appends `text` escaped for XML; characters XML 1.0 forbids (most C0 controls, lone
/// surrogates cannot occur in a `str`, U+FFFE/U+FFFF) are dropped.
fn escape_into(out: &mut String, text: &str, attribute: bool) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(ch),
            c if (c as u32) < 0x20 || c == '\u{fffe}' || c == '\u{ffff}' => {}
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_nested_elements_with_escaped_attributes_and_text() {
        let mut xml = Xml::fragment();
        xml.open("w:p", &[("a", "x\"<y")])
            .text_element("w:t", &[], "A & B <c>")
            .empty("w:br", &[]);
        assert_eq!(
            xml.finish(),
            "<w:p a=\"x&quot;&lt;y\"><w:t>A &amp; B &lt;c&gt;</w:t><w:br/></w:p>"
        );
    }

    #[test]
    fn drops_characters_xml_forbids() {
        let mut xml = Xml::fragment();
        xml.text_element("t", &[], "a\u{1}b\u{ffff}c\td");
        assert_eq!(xml.finish(), "<t>abc\td</t>");
    }

    #[test]
    fn a_document_starts_with_the_declaration() {
        let mut xml = Xml::document();
        xml.raw("<r/>").close();
        assert!(xml.finish().starts_with("<?xml version=\"1.0\""));
    }
}
