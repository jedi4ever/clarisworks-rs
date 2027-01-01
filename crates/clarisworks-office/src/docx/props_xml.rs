//! The document properties parts: `docProps/core.xml` (title, author, …, the conversion
//! time) and `docProps/app.xml`.

use super::model::CoreProperties;
use crate::xml::Xml;

/// `docProps/core.xml`; empty fields are left out.
#[must_use]
pub fn core(properties: &CoreProperties) -> String {
    let mut xml = Xml::document();
    xml.open(
        "cp:coreProperties",
        &[
            (
                "xmlns:cp",
                "http://schemas.openxmlformats.org/package/2006/metadata/core-properties",
            ),
            ("xmlns:dc", "http://purl.org/dc/elements/1.1/"),
            ("xmlns:dcterms", "http://purl.org/dc/terms/"),
            ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        ],
    );
    let fields = [
        ("dc:title", &properties.title),
        ("dc:subject", &properties.subject),
        ("dc:creator", &properties.creator),
        ("cp:keywords", &properties.keywords),
        ("dc:description", &properties.description),
        ("cp:version", &properties.version),
    ];
    for (name, value) in fields.iter().filter(|(_, v)| !v.is_empty()) {
        xml.text_element(name, &[], value);
    }
    if let Some(at) = &properties.created {
        for name in ["dcterms:created", "dcterms:modified"] {
            xml.text_element(name, &[("xsi:type", "dcterms:W3CDTF")], at);
        }
    }
    xml.finish()
}

/// `docProps/app.xml`: the application that wrote the file.
#[must_use]
pub fn app() -> String {
    let mut xml = Xml::document();
    xml.open(
        "Properties",
        &[(
            "xmlns",
            "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties",
        )],
    );
    xml.text_element("Application", &[], "clarisworks-rs");
    xml.finish()
}
