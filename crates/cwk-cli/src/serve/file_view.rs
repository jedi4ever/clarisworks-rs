//! Where a document sits: its neighbours in the index order, its folder and its positions.

/// What the file page shows.
#[derive(Debug, Clone, Default)]
pub struct FileView {
    /// Path relative to the root, as requested.
    pub path: String,
    pub tab: &'static str,
    pub query: String,
    pub encoding: &'static str,
    pub previous: Option<String>,
    pub following: Option<String>,
    /// 1-based position among the documents of the search, and how many there are.
    pub position: Option<(usize, usize)>,
    /// The documents of the search in the same folder (the sidebar), in index order.
    pub folder: Vec<String>,
    /// Tabs with nothing to show for this document (`tables`, `pictures`).
    pub empty_tabs: Vec<&'static str>,
    /// The page asked for with `?page=N` (from 1): the document frame and the PDF open there
    /// (`pages.js` clamps it once the page count is known, ADR 0065).
    pub page: Option<usize>,
}

/// The folder part of `path` (`""` at the top level).
#[must_use]
pub fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

impl FileView {
    /// Fills previous/next, positions and the folder from `documents` (the index order,
    /// already filtered by the search).
    #[must_use]
    pub fn locate(mut self, documents: &[String]) -> FileView {
        let index = documents.iter().position(|p| *p == self.path);
        self.previous = index.and_then(|i| i.checked_sub(1)).map(|i| documents[i].clone());
        self.following = index.and_then(|i| documents.get(i + 1).cloned());
        self.position = index.map(|i| (i + 1, documents.len()));
        let folder = folder_of(&self.path);
        self.folder = documents
            .iter()
            .filter(|p| folder_of(p) == folder)
            .cloned()
            .collect();
        self
    }

    /// 1-based position in the folder, and the folder's size.
    #[must_use]
    pub fn folder_position(&self) -> Option<(usize, usize)> {
        let index = self.folder.iter().position(|p| *p == self.path)?;
        Some((index + 1, self.folder.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn located(path: &str, documents: &[&str]) -> FileView {
        let documents: Vec<String> = documents.iter().map(ToString::to_string).collect();
        FileView {
            path: path.into(),
            ..FileView::default()
        }
        .locate(&documents)
    }

    #[test]
    fn neighbours_cross_folders_but_the_folder_does_not() {
        let view = located("b/2", &["a/1", "b/1", "b/2", "c/1", "top"]);
        assert_eq!(view.previous.as_deref(), Some("b/1"));
        assert_eq!(view.following.as_deref(), Some("c/1"));
        assert_eq!(view.position, Some((3, 5)));
        assert_eq!(view.folder, ["b/1", "b/2"]);
        assert_eq!(view.folder_position(), Some((2, 2)));
        assert_eq!(folder_of("top"), "");
        assert_eq!(located("top", &["a/1", "top"]).folder, ["top"]);
    }

    #[test]
    fn a_document_outside_the_search_has_no_neighbours() {
        let view = located("x/y", &["a", "b"]);
        assert_eq!((view.previous, view.following, view.position), (None, None, None));
        assert_eq!(view.folder, Vec::<String>::new());
        assert_eq!(located("only", &["only"]).position, Some((1, 1)));
    }
}
