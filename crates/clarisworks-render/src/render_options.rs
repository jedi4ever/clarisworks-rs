//! Rendering choices beyond the document and the encoding, for every output format.

use crate::build::field_clock::ConversionTime;
use crate::html_writer::HtmlImages;

/// Rendering choices beyond the document and the encoding. The default leaves date and time
/// fields empty and keeps HTML pictures at full resolution. Build one with
/// `RenderOptions::default().now(..).images(..)`, or set options on a [`crate::Converter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct RenderOptions {
    /// What date and time fields show; `None` leaves them empty (ADR 0024).
    pub now: Option<ConversionTime>,
    /// How HTML output encodes pictures ([`HtmlImages::FitToFrame`] for screen display
    /// only); PDF output ignores it.
    pub images: HtmlImages,
    /// Whether a presentation prints each slide's notes page after the slide. Off by
    /// default, like AppleWorks, which prints the slides only unless asked.
    pub slide_notes: bool,
}

impl RenderOptions {
    /// These options with date and time fields showing `now`.
    #[must_use]
    pub fn now(mut self, now: ConversionTime) -> Self {
        self.now = Some(now);
        self
    }

    /// These options with (`true`) or without each slide's notes page after the slide.
    #[must_use]
    pub fn slide_notes(mut self, notes: bool) -> Self {
        self.slide_notes = notes;
        self
    }

    /// These options with HTML pictures encoded as `images` says.
    #[must_use]
    pub fn images(mut self, images: HtmlImages) -> Self {
        self.images = images;
        self
    }
}
