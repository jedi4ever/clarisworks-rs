//! Where frames go: the zone graph, the reading order used by
//! `Document::plain_text`, and page placement (`Document::layout`). ADR 0014.

mod body_order;
mod drawing_grid;
mod header_footer;
mod library_sheet;
mod pages;
mod picture_rules;
mod placement;
mod reading_order;
mod roles;
mod roots;
mod slide_text;
mod slides;
mod table_cells;
mod table_order;
mod text_pieces;
mod zone_graph;

pub use body_order::body_reading_order;
pub use drawing_grid::{drawing_grid, DrawingGrid};
pub use library_sheet::{entry_objects, library_sheet, LibrarySheetCell, LibrarySheetPage};
pub use placement::{layout_pages, zone_objects, PageLayout, PlacedObject};
pub use reading_order::text_reading_order;
pub use slide_text::slide_reading_order;
pub use text_pieces::TextPiece;
