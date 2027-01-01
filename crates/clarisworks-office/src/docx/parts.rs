//! The fixed parts of a DOCX package: content types, package relationships, styles,
//! settings (the document properties: `props_xml.rs`).

use crate::units::twips;
use crate::xml::Xml;

/// The namespaces a `WordprocessingML` part declares.
pub const NAMESPACES: [(&str, &str); 8] = [
    (
        "xmlns:w",
        "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
    ),
    (
        "xmlns:r",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    ),
    (
        "xmlns:wp",
        "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing",
    ),
    ("xmlns:a", "http://schemas.openxmlformats.org/drawingml/2006/main"),
    (
        "xmlns:pic",
        "http://schemas.openxmlformats.org/drawingml/2006/picture",
    ),
    (
        "xmlns:wps",
        "http://schemas.microsoft.com/office/word/2010/wordprocessingShape",
    ),
    (
        "xmlns:mc",
        "http://schemas.openxmlformats.org/markup-compatibility/2006",
    ),
    (
        "xmlns:w14",
        "http://schemas.microsoft.com/office/word/2010/wordml",
    ),
];

const MAIN: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// Relationship type `name` of the office document namespace.
#[must_use]
pub fn rel_type(name: &str) -> String {
    format!("{REL}/{name}")
}

/// `[Content_Types].xml` for the given `(part path, content type suffix)` overrides.
#[must_use]
pub fn content_types(overrides: &[(String, &str)]) -> String {
    let mut xml = Xml::document();
    xml.open(
        "Types",
        &[(
            "xmlns",
            "http://schemas.openxmlformats.org/package/2006/content-types",
        )],
    );
    let defaults = [
        ("rels", "application/vnd.openxmlformats-package.relationships+xml"),
        ("xml", "application/xml"),
        ("png", "image/png"),
        ("jpeg", "image/jpeg"),
    ];
    for (extension, kind) in defaults {
        xml.empty("Default", &[("Extension", extension), ("ContentType", kind)]);
    }
    let fixed = [
        (
            "/docProps/core.xml".to_string(),
            "application/vnd.openxmlformats-package.core-properties+xml",
        ),
        (
            "/docProps/app.xml".to_string(),
            "application/vnd.openxmlformats-officedocument.extended-properties+xml",
        ),
    ];
    for (part, kind) in overrides
        .iter()
        .map(|(p, k)| (p.clone(), format!("{MAIN}.{k}+xml")))
        .chain(fixed.iter().map(|(p, k)| (p.clone(), (*k).to_string())))
    {
        xml.empty("Override", &[("PartName", &part), ("ContentType", &kind)]);
    }
    xml.finish()
}

/// `_rels/.rels`: the main document and the two property parts.
#[must_use]
pub fn package_rels() -> String {
    super::context::rels_xml(&[
        (
            "rId1".into(),
            rel_type("officeDocument"),
            "word/document.xml".into(),
        ),
        (
            "rId2".into(),
            "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties".into(),
            "docProps/core.xml".into(),
        ),
        (
            "rId3".into(),
            rel_type("extended-properties"),
            "docProps/app.xml".into(),
        ),
    ])
}

/// `word/styles.xml`: defaults of Times New Roman 12 pt, no space after paragraphs, single
/// lines and no widow control (AppleWorks breaks lines and pages without it).
#[must_use]
pub fn styles() -> String {
    let mut xml = Xml::document();
    xml.open("w:styles", &NAMESPACES[..1]);
    xml.open("w:docDefaults", &[])
        .open("w:rPrDefault", &[])
        .open("w:rPr", &[]);
    let font = "Times New Roman";
    xml.empty(
        "w:rFonts",
        &[
            ("w:ascii", font),
            ("w:hAnsi", font),
            ("w:cs", font),
            ("w:eastAsia", font),
        ],
    );
    xml.empty("w:sz", &[("w:val", "24")])
        .empty("w:szCs", &[("w:val", "24")]);
    xml.close().close().open("w:pPrDefault", &[]).open("w:pPr", &[]);
    xml.empty("w:widowControl", &[("w:val", "0")]);
    xml.empty(
        "w:spacing",
        &[
            ("w:before", "0"),
            ("w:after", "0"),
            ("w:line", "240"),
            ("w:lineRule", "auto"),
        ],
    );
    xml.close().close().close();
    xml.open(
        "w:style",
        &[
            ("w:type", "paragraph"),
            ("w:default", "1"),
            ("w:styleId", "Normal"),
        ],
    );
    xml.empty("w:name", &[("w:val", "Normal")])
        .empty("w:qFormat", &[])
        .close();
    xml.finish()
}

/// `word/settings.xml` with the default tab interval (points) and the footnote separators.
#[must_use]
pub fn settings(default_tab: f32, footnotes: bool) -> String {
    let mut xml = Xml::document();
    xml.open("w:settings", &NAMESPACES[..1]);
    xml.empty("w:defaultTabStop", &[("w:val", &twips(default_tab.max(1.0)))]);
    if footnotes {
        xml.open("w:footnotePr", &[])
            .empty("w:footnote", &[("w:id", "-1")])
            .empty("w:footnote", &[("w:id", "0")])
            .close();
    }
    xml.open("w:compat", &[]).empty(
        "w:compatSetting",
        &[
            ("w:name", "compatibilityMode"),
            ("w:uri", "http://schemas.microsoft.com/office/word"),
            ("w:val", "15"),
        ],
    );
    xml.finish()
}

#[cfg(test)]
#[path = "parts_test.rs"]
mod tests;
