//! Resource limits for untrusted input (ADR 0017).
//!
//! The chained checks of ADR 0005 keep false frames out, but a hostile file can still make an
//! honest scan expensive: a text chunk may itself hold a valid `DSET` frame, so nested frames
//! copy the same bytes once per level (quadratic memory and time). [`Limits`] bounds the input
//! size, the number of structures kept and the text copied in total; [`crate::parse_with`]
//! applies them. The defaults sit far above anything in the sample corpus (largest file
//! 1.2 MB) and in the range other readers use (`docs/learnings/other-repos.md`).

use std::fmt;

/// Caps applied by [`crate::parse_with`]. Start from [`Limits::default`] and set fields; the
/// struct is `non_exhaustive` so new caps can be added without breaking callers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Largest input accepted, in bytes. Default 512 MiB: AppleWorks 6 documents with
    /// embedded photos reach about 100 MB, and every read is bounded by the file itself.
    pub max_file_bytes: usize,
    /// Most text frames kept. Default 4096.
    pub max_text_frames: usize,
    /// Most text bytes copied out of all frames together. Default 16 MiB.
    pub max_text_bytes: usize,
    /// Most pictures kept. Default 4096.
    pub max_pictures: usize,
    /// Most graphic objects kept, over all graphics zones together. Default 262144.
    pub max_graphic_objects: usize,
    /// Most pixels one QuickTime image may declare (width × height); a decoder
    /// sizes its buffer from them. Default 2^28 (the private set's largest: 3.3 million).
    pub max_quicktime_pixels: usize,
    /// Most marks (bookmarks and links) kept. Default 4096.
    pub max_marks: usize,
    /// Most entries in one presentation slide list (masters, slides, notes pages); a
    /// longer list is not read. Default 4096.
    pub max_slides: usize,
    /// Most entries one clip-art library may hold; a longer library is refused. Default
    /// 4096 (the 54 public libraries hold 3 to 83).
    pub max_library_entries: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_file_bytes: 512 << 20,
            max_text_frames: 4096,
            max_text_bytes: 16 << 20,
            max_pictures: 4096,
            max_graphic_objects: 1 << 18,
            max_quicktime_pixels: 1 << 28,
            max_marks: 4096,
            max_slides: 4096,
            max_library_entries: 4096,
        }
    }
}

impl Limits {
    /// No caps at all: the behaviour of [`crate::parse`]. Only for trusted input.
    #[must_use]
    pub fn unlimited() -> Self {
        Limits {
            max_file_bytes: usize::MAX,
            max_text_frames: usize::MAX,
            max_text_bytes: usize::MAX,
            max_pictures: usize::MAX,
            max_graphic_objects: usize::MAX,
            max_quicktime_pixels: usize::MAX,
            max_marks: usize::MAX,
            max_slides: usize::MAX,
            max_library_entries: usize::MAX,
        }
    }

    /// The cap for one kind of resource.
    #[must_use]
    pub fn limit(&self, kind: LimitKind) -> usize {
        match kind {
            LimitKind::FileBytes => self.max_file_bytes,
            LimitKind::TextFrames => self.max_text_frames,
            LimitKind::TextBytes => self.max_text_bytes,
            LimitKind::Pictures => self.max_pictures,
            LimitKind::GraphicObjects => self.max_graphic_objects,
            LimitKind::QuickTimePixels => self.max_quicktime_pixels,
            LimitKind::Marks => self.max_marks,
            LimitKind::LibraryEntries => self.max_library_entries,
        }
    }

    /// `Ok` while `reached` stays within the cap for `kind`.
    ///
    /// # Errors
    ///
    /// [`LimitExceeded`] naming the kind, the cap and the value reached.
    pub fn check(&self, kind: LimitKind, reached: usize) -> Result<(), LimitExceeded> {
        let limit = self.limit(kind);
        if reached > limit {
            return Err(LimitExceeded { kind, limit, reached });
        }
        Ok(())
    }
}

/// The resource a [`Limits`] field caps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitKind {
    /// The input's size in bytes ([`Limits::max_file_bytes`]).
    FileBytes,
    /// Text frames ([`Limits::max_text_frames`]).
    TextFrames,
    /// Text bytes over all frames ([`Limits::max_text_bytes`]).
    TextBytes,
    /// Pictures ([`Limits::max_pictures`]).
    Pictures,
    /// Graphic objects ([`Limits::max_graphic_objects`]).
    GraphicObjects,
    /// Pixels of one QuickTime image ([`Limits::max_quicktime_pixels`]).
    QuickTimePixels,
    /// Bookmarks and links ([`Limits::max_marks`]).
    Marks,
    /// Entries of a clip-art library ([`Limits::max_library_entries`]).
    LibraryEntries,
}

/// A cap was passed: which one, its value, and the value reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitExceeded {
    /// Which cap was passed.
    pub kind: LimitKind,
    /// The cap's value.
    pub limit: usize,
    /// The value the input reached.
    pub reached: usize,
}

impl fmt::Display for LimitExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.kind {
            LimitKind::FileBytes => "file too large",
            LimitKind::TextFrames => "too many text frames",
            LimitKind::TextBytes => "too much text",
            LimitKind::Pictures => "too many pictures",
            LimitKind::GraphicObjects => "too many graphic objects",
            LimitKind::QuickTimePixels => "QuickTime image too large",
            LimitKind::Marks => "too many marks",
            LimitKind::LibraryEntries => "too many library entries",
        };
        write!(f, "{what}: limit {}, reached {}", self.limit, self.reached)
    }
}

impl std::error::Error for LimitExceeded {}

#[cfg(test)]
mod tests {
    use super::{LimitKind, Limits};

    #[test]
    fn check_allows_the_limit_itself_and_refuses_one_more() {
        let limits = Limits {
            max_pictures: 2,
            ..Limits::default()
        };
        assert!(limits.check(LimitKind::Pictures, 2).is_ok());
        let err = limits.check(LimitKind::Pictures, 3).unwrap_err();
        assert_eq!((err.limit, err.reached), (2, 3));
    }

    #[test]
    fn unlimited_never_refuses() {
        assert!(Limits::unlimited()
            .check(LimitKind::FileBytes, usize::MAX)
            .is_ok());
    }
}
