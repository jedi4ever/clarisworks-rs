//! **Unstable building blocks, not part of the documented API** (ADR 0038): the layout
//! stages, fonts, Markdown pieces and picture decoders the CLI, the wasm crate and this
//! crate's tests use. They change whenever the renderer does, without notice in the
//! CHANGELOG. Use the crate root instead: [`crate::prelude`], [`crate::Converter`], the
//! `render_*` functions and the two-stage [`crate::build_pages`] / [`crate::write_pdf`].

// The module is `doc(hidden)`, so rustdoc cannot resolve the links its own docs make between
// hidden items; they are for readers of the source.
#![allow(rustdoc::broken_intra_doc_links)]

#[path = "build/mod.rs"]
pub mod build;
#[path = "fonts/mod.rs"]
pub mod fonts;
#[path = "inline_object.rs"]
pub mod inline_object;
#[path = "layout/mod.rs"]
pub mod layout;
#[path = "links/mod.rs"]
pub mod links;
#[path = "markdown_writer/mod.rs"]
pub mod markdown_writer;
#[path = "metadata.rs"]
pub mod metadata;
#[path = "pict/mod.rs"]
pub mod pict;
#[path = "run_field.rs"]
pub mod run_field;
