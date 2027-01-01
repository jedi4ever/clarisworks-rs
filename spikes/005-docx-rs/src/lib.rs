//! The five hard DOCX cases of the ADR 0078 spike, each as (a) our own PDF of the same content
//! (the reference), (b) our DOCX writer's model, (c) a `docx-rs` document (or why it cannot be
//! written). Geometry on a US Letter page with one-inch margins, in points.

pub mod cases;
pub mod with_docx_rs;

use clarisworks_render::model::RenderPage;

/// One spike case.
pub struct Case {
    /// Short name, e.g. `1-hanging-indent`.
    pub name: &'static str,
    /// Our PDF writer's page for the same content.
    pub reference: RenderPage,
    /// The same content for our DOCX writer.
    pub ours: clarisworks_office::docx::DocxDocument,
}
