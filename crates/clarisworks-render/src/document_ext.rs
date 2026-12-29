//! The high-level flow on [`Document`] itself (ADR 0038): `use clarisworks_render::prelude::*`
//! and an opened document answers `to_pdf()`, `to_html()`, `to_markdown()`, `to_svg()`.

use crate::{Converter, OutputFile, RenderError};
use clarisworks::Document;

mod sealed {
    pub trait Sealed {}
    impl Sealed for clarisworks::Document {}
}

/// Conversions on a parsed [`Document`], with the defaults of [`Converter`] (detected
/// encoding, empty date and time fields, full-resolution pictures). Implemented for
/// [`Document`] only (sealed), so methods can be added later without breaking anyone.
pub trait DocumentExt: sealed::Sealed {
    /// A [`Converter`] to set options on before converting.
    fn convert(&self) -> Converter<'_>;

    /// The document as PDF bytes.
    ///
    /// # Errors
    ///
    /// [`RenderError`] when a bundled font or the PDF library fails (not expected).
    fn to_pdf(&self) -> Result<Vec<u8>, RenderError> {
        self.convert().pdf()
    }

    /// The document as one self-contained HTML page (no script, pictures inside).
    ///
    /// # Errors
    ///
    /// As [`DocumentExt::to_pdf`].
    fn to_html(&self) -> Result<String, RenderError> {
        self.convert().html()
    }

    /// The document as Markdown (CommonMark + GFM), `\[picture N\]` for pictures.
    fn to_markdown(&self) -> String {
        self.convert().markdown()
    }

    /// One SVG document per page of the drawing layout.
    fn to_svg(&self) -> Vec<String> {
        self.convert().svg()
    }

    /// How many pages the PDF and HTML have (lays the document out).
    ///
    /// # Errors
    ///
    /// As [`DocumentExt::to_pdf`].
    fn page_count(&self) -> Result<usize, RenderError> {
        self.convert().page_count()
    }

    /// Every picture, the saved preview, every painting bitmap and EPS program as a file
    /// named after `stem` (normally the document's file name without extension): see
    /// [`crate::picture_files`].
    fn picture_files(&self, stem: &str) -> Vec<OutputFile>;
}

impl DocumentExt for Document {
    fn convert(&self) -> Converter<'_> {
        Converter::new(self)
    }

    fn picture_files(&self, stem: &str) -> Vec<OutputFile> {
        crate::picture_files(self, stem)
    }
}

/// Everything the quick start needs: `use clarisworks_render::prelude::*;`.
///
/// [`open`](clarisworks::open), [`open_bytes`](clarisworks::open_bytes) and
/// [`open_with`](clarisworks::open_with) read a file safely; [`DocumentExt`] adds the
/// conversions to [`Document`]; [`Converter`] holds options; [`Encoding`](clarisworks::Encoding)
/// names a text encoding.
pub mod prelude {
    pub use crate::{Converter, DocumentExt};
    pub use clarisworks::{open, open_bytes, open_with, Document, Encoding};
}
