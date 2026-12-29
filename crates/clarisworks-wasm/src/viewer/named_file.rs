//! A file a tab offers for download.

/// A file a tab offers (CSV table, picture): name, MIME type, a one-line note and the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedFile {
    pub(crate) name: String,
    pub(crate) mime: &'static str,
    pub(crate) note: String,
    pub(crate) bytes: Vec<u8>,
}

impl NamedFile {
    /// The download name, `<stem>-sheet<zone>.csv`, `<stem>-picture-<n>.png`, ...
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The MIME type for the Blob.
    #[must_use]
    pub fn mime(&self) -> &'static str {
        self.mime
    }

    /// Size, format and offset, as `cwk images` prints them (empty for tables).
    #[must_use]
    pub fn note(&self) -> &str {
        &self.note
    }

    /// The file's bytes, full resolution.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
