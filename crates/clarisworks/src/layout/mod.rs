//! Where frames go: the zone graph, the reading order used by
//! `Document::plain_text`, and page placement (`Document::layout`). ADR 0014.

mod header_footer;
mod page_setup;
mod pages;
mod picture_rules;
mod reading_order;
mod roles;
mod roots;
mod text_pieces;
mod zone_graph;

pub use page_setup::{parse_page_setup, PageSetup};
pub use reading_order::text_reading_order;
pub use text_pieces::TextPiece;
