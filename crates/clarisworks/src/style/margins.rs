//! Page margins (re-exported from `page_setup`).

use serde::Serialize;

/// Page margins in points, as stored. libmwaw subtracts 50 pt from the
/// right and bottom margins on output; that is not applied here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Margins {
    /// Top margin.
    pub top: f32,
    /// Left margin.
    pub left: f32,
    /// Bottom margin.
    pub bottom: f32,
    /// Right margin.
    pub right: f32,
}
