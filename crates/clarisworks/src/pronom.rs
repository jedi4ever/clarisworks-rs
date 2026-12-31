//! PRONOM format ids (The National Archives' registry; Siegfried 1.11.9 reports them):
//! one per generation and document kind, from the header bytes alone. fmt/736 is
//! ClarisWorks 1 of any kind and fmt/737 ClarisWorks 2–3 of an unknown kind (PRONOM's
//! generic entries); generations 2–3 are fmt/845–849, 4 fmt/738–742, 5 fmt/743–747, 6
//! fmt/748–753 (drawing, word processing, spreadsheet, database, painting, then the
//! AppleWorks 6 presentation). Checked: Siegfried's id equals this one for all 365 corpus
//! files (`docs/learnings/other-parsers.md`).

use crate::{DocumentKind, Generation, Header};

impl Header {
    /// The PRONOM id (`fmt/…`) of this generation and kind; `None` for a kind PRONOM has no
    /// entry for (an unknown kind byte from generation 4 on, a presentation before 6).
    #[must_use]
    pub fn pronom_id(&self) -> Option<&'static str> {
        let index = match self.kind {
            DocumentKind::Drawing => 0,
            DocumentKind::WordProcessing => 1,
            DocumentKind::Spreadsheet => 2,
            DocumentKind::Database => 3,
            DocumentKind::Painting => 4,
            DocumentKind::Presentation => 5,
            DocumentKind::Unknown(_) => 6,
        };
        let ids: &[&'static str] = match self.generation {
            Generation::ClarisWorks1 => return Some("fmt/736"),
            Generation::ClarisWorks2To3 => &["fmt/845", "fmt/846", "fmt/847", "fmt/848", "fmt/849"],
            Generation::ClarisWorks4 => &["fmt/738", "fmt/739", "fmt/740", "fmt/741", "fmt/742"],
            Generation::ClarisWorks5 => &["fmt/743", "fmt/744", "fmt/745", "fmt/746", "fmt/747"],
            Generation::AppleWorks6 => &["fmt/748", "fmt/749", "fmt/750", "fmt/751", "fmt/752", "fmt/753"],
        };
        match ids.get(index) {
            Some(id) => Some(id),
            None if self.generation == Generation::ClarisWorks2To3 && index == 6 => Some("fmt/737"),
            None => None,
        }
    }
}
