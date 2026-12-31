//! The info pane's facts beyond the summary (ADR 0060): what needs the encoding or the
//! layout. The JSON is [`clarisworks_render::viewer_info_json`], the function `cwk serve`'s
//! `/info.json` uses too (ADR 0065), so both viewers show the same facts.

use super::OpenedDocument;

impl OpenedDocument {
    /// The facts as a JSON object: `pages`, `version`, `fonts` (names, in table order,
    /// without repeats), `words`, `characters` (of the plain text, without line breaks),
    /// `charts`, `movies`, `slides` and `masters` (presentations, else `null`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name or the layout's message.
    pub fn document_info(&self, encoding: &str) -> Result<String, String> {
        let pages = self.page_count(encoding)?;
        let chosen = self.encoding(encoding)?;
        Ok(clarisworks_render::viewer_info_json(&self.doc, chosen, pages))
    }
}
