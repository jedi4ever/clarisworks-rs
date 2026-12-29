//! Rendering choices beyond the document and the encoding, for every output format.

use crate::build::field_clock::ConversionTime;
use crate::html_writer::HtmlImages;

/// Rendering choices beyond the document and the encoding. The default leaves date and time
/// fields empty and keeps HTML pictures at full resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderOptions {
    /// What date and time fields show; `None` leaves them empty (ADR 0024).
    pub now: Option<ConversionTime>,
    /// How HTML output encodes pictures ([`HtmlImages::FitToFrame`] for screen display
    /// only); PDF output ignores it.
    pub images: HtmlImages,
}
